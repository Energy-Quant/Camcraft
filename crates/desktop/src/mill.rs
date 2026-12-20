//! Offline planar milling draft from CamCraft's recognized faces and tool catalog.
mod accessories;
mod blank;
mod chain;
mod motion;
mod preview;
pub(crate) mod removal;
#[cfg(test)]
mod tests;

use crate::{
    post::{Axes, Process, Profile},
    strategy::Strategy,
    surfaces::Part,
    tooling::{self, Cut, Rates},
    types::Overlay,
};
pub use accessories::Accessories;
pub(crate) use blank::{Blank, Origin, StockSpec};
pub(crate) use chain::{MAX_OPERATIONS, Operation, Plan};
pub use motion::MotionStats;
use preview::Preview;
use std::{
    collections::VecDeque,
    sync::{Arc, OnceLock},
};

const HISTORY_LIMIT: usize = 32;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Setup {
    pub face: Option<usize>,
    pub cut: Cut,
    pub axes: Axes,
    pub profile: Profile,
    pub accessories: Accessories,
    pub stock: StockSpec,
    pub strategy: Strategy,
    /// Z clearance above the nominal top of the part plus ap, not the jaw offset.
    pub clearance_mm: f64,
    pub build: bool,
}

impl Setup {
    pub(crate) fn default_clearance_mm() -> f64 {
        5.0
    }

    pub(crate) fn validate_clearance(self) -> Result<(), String> {
        if !(1.0..=100.0).contains(&self.clearance_mm) {
            return Err("Зазор над заготовкой должен быть от 1 до 100 мм.".into());
        }
        Ok(())
    }

    fn pass_restriction(self) -> Option<&'static str> {
        (self.axes != Axes::Three).then_some("Плоские проходы доступны только в режиме «3 оси».")
    }
}

#[derive(Clone, Copy, Debug)]
pub enum Command {
    Select(Option<usize>),
    Cut(Cut),
    Axes(Axes),
    Profile(Profile),
    Accessories(Accessories),
    Stock(StockSpec),
    Strategy(Strategy),
    Clearance(f64),
    Build,
    Clear,
    Append,
    Activate(u32),
    Earlier,
    Later,
    Remove,
    Undo,
    Redo,
}

pub struct Job {
    pub part: Arc<Part>,
    pub setup: Setup,
    pub datum: Option<preview::Datum>,
    pub rates: Result<Rates, String>,
    pub length_mm: f64,
    pub segments: usize,
    pub seconds: f64,
    pub motion: Option<MotionStats>,
    pub(crate) path: Option<Arc<camcraft_cl::cl::Toolpath>>,
    pub message: String,
    pub overlay: Option<Arc<Overlay>>,
    model_overlay: Option<Arc<Overlay>>,
    bounds: OnceLock<Option<camcraft_geometry::geometry::Aabb>>,
    plan: Plan,
    routes: Vec<chain::Route>,
    undo: VecDeque<Plan>,
    redo: Vec<Plan>,
}

impl Job {
    pub fn new(part: Arc<Part>) -> Self {
        let setup = Setup {
            face: part.faces.iter().position(|face| face.eligible),
            cut: Cut::default(),
            axes: Axes::Three,
            profile: Profile::new(Process::Mill(Axes::Three)),
            accessories: Accessories::default(),
            stock: StockSpec::default(),
            strategy: Strategy::default(),
            clearance_mm: Setup::default_clearance_mm(),
            build: false,
        };
        let rates = tooling::rates(setup.cut);
        let message = status(&part, setup, &rates);
        let preview = Preview::new(&part, setup.face);
        let model_overlay = preview.overlay.map(Arc::new);
        Self {
            part,
            setup,
            datum: preview.datum,
            rates,
            length_mm: 0.0,
            segments: 0,
            seconds: 0.0,
            motion: preview.motion,
            path: None,
            message,
            overlay: model_overlay.clone(),
            model_overlay,
            bounds: OnceLock::new(),
            plan: Plan::single(setup),
            routes: Vec::new(),
            undo: VecDeque::new(),
            redo: Vec::new(),
        }
    }

    /// Rebuild all derived state without putting a synthetic edit in the history.
    pub fn restore(part: Arc<Part>, setup: Setup) -> Result<Self, String> {
        Self::restore_plan(part, Plan::single(setup))
    }

    pub(crate) fn restore_plan(part: Arc<Part>, plan: Plan) -> Result<Self, String> {
        let mut job = Self::new(part);
        job.install(plan, false, true)?;
        Ok(job)
    }

    pub(crate) fn plan(&self) -> &Plan {
        &self.plan
    }

    pub fn apply(&mut self, command: Command) -> Result<(), String> {
        let result = self.apply_command(command);
        if let Err(error) = &result {
            self.message = error.clone();
        }
        result
    }

    fn install(&mut self, plan: Plan, assembly: bool, loading: bool) -> Result<(), String> {
        plan.validate()?;
        let active = plan
            .operations
            .get(plan.active)
            .ok_or("Нет активной операции.")?
            .setup;
        let mut routes = Vec::new();
        let mut moves = 0usize;
        for (index, operation) in plan.operations.iter().enumerate() {
            if index == plan.active || (!operation.setup.build && !loading) {
                continue;
            }
            let reused = if !loading && self.plan.operations.get(index) == Some(operation) {
                self.routes.get(index).cloned()
            } else {
                None
            };
            let route = if reused.is_some() {
                reused
            } else {
                let mut scratch = Job::new(self.part.clone());
                scratch
                    .commit(operation.setup, false)
                    .map_err(|error| format!("Операция {:03}: {error}", chain::position(index)))?
            };
            if let Some(route) = route {
                chain::add_moves(&mut moves, route.motion.moves)?;
                routes.push(route);
            }
        }
        if active.build && plan.active > routes.len() {
            return Err("Не все предшествующие операции построены.".into());
        }
        let remaining = chain::MAX_CHAIN_MOVES
            .checked_sub(moves)
            .ok_or_else(chain::moves_error)?;
        if let Some(route) = self
            .commit_limited(active, assembly, Some(remaining))
            .map_err(|error| format!("Операция {:03}: {error}", chain::position(plan.active)))?
        {
            routes.insert(plan.active, route);
        }
        self.plan = plan;
        self.routes = routes;
        Ok(())
    }

    fn check_setup(&self, setup: Setup, check_blank: bool) -> Result<Rates, String> {
        setup.profile.validate(Process::Mill(setup.axes))?;
        setup.validate_clearance()?;
        setup.stock.validate()?;
        if setup
            .face
            .is_some_and(|index| self.part.faces.get(index).is_none())
        {
            return Err("Выбранная поверхность отсутствует".into());
        }
        setup.accessories.validate()?;
        let rates = tooling::rates(setup.cut)?;
        // Merely inspecting a sheet does not require a volumetric blank; blank-affecting
        // shared settings are checked whenever they change or a build asks for them.
        if check_blank {
            setup.blank(self.part_bounds()?)?;
        }
        Ok(rates)
    }

    fn commit(
        &mut self,
        setup: Setup,
        show_assembly: bool,
    ) -> Result<Option<chain::Route>, String> {
        self.commit_limited(setup, show_assembly, None)
    }

    fn commit_limited(
        &mut self,
        setup: Setup,
        show_assembly: bool,
        moves_left: Option<usize>,
    ) -> Result<Option<chain::Route>, String> {
        let check_blank = setup.build || setup.stock != self.setup.stock;
        let rates = self.check_setup(setup, check_blank)?;
        let mut preview = Preview::new(&self.part, setup.face);
        preview.decorate(&self.part, setup, &self.bounds)?;
        if setup.build {
            preview.build(&self.part, setup, &rates, self.part_bounds()?)?;
            if let Some(left) = moves_left {
                let moves = preview.motion.map_or(0, |motion| motion.moves);
                if moves > left {
                    return Err(chain::moves_error());
                }
            }
        }
        let route = if setup.build {
            let Some(path) = preview.path.clone() else {
                return Err("Построенная операция не дала контрольный путь.".into());
            };
            let Some(motion) = preview.motion else {
                return Err("Построенная операция не дала статистику ходов.".into());
            };
            Some(chain::Route { path, motion })
        } else {
            None
        };
        let model_overlay = preview.overlay.map(Arc::new);
        let overlay = if show_assembly {
            if setup.cut == self.setup.cut && self.assembly_visible() {
                self.overlay.clone()
            } else {
                Some(preview::assembly(setup.cut)?)
            }
        } else {
            model_overlay.clone()
        };

        self.setup = setup;
        self.datum = preview.datum;
        self.rates = Ok(rates);
        self.length_mm = preview.length_mm;
        self.segments = preview.segments;
        self.seconds = preview.seconds;
        self.motion = preview.motion;
        self.path = preview.path;
        self.message = status(&self.part, setup, &self.rates);
        self.model_overlay = model_overlay;
        self.overlay = overlay;
        Ok(route)
    }

    fn push_undo(&mut self, plan: Plan) {
        if self.undo.len() == HISTORY_LIMIT {
            self.undo.pop_front();
        }
        self.undo.push_back(plan);
    }

    pub fn can_undo(&self) -> bool {
        !self.undo.is_empty()
    }

    pub fn can_redo(&self) -> bool {
        !self.redo.is_empty()
    }

    pub fn show_assembly(&mut self, on: bool) -> Result<(), String> {
        if on == self.assembly_visible() {
            return Ok(());
        }
        if on {
            match preview::assembly(self.setup.cut) {
                Ok(overlay) => self.overlay = Some(overlay),
                Err(error) => {
                    self.message = error.clone();
                    return Err(error);
                }
            }
        } else {
            self.overlay = self.model_overlay.clone();
        }
        self.message = status(&self.part, self.setup, &self.rates);
        Ok(())
    }

    pub fn assembly_visible(&self) -> bool {
        self.overlay
            .as_ref()
            .is_some_and(|overlay| overlay.isolated.is_some())
    }
}

fn status(part: &Part, setup: Setup, rates: &Result<Rates, String>) -> String {
    if let Err(error) = rates {
        return error.clone();
    }
    if let Some(reason) = setup.pass_restriction() {
        return reason.into();
    }
    if setup.build {
        return format!(
            "Черновые проходы по грани, съём над плоскостью — {:.3} мм. Время резания без врезаний и переходов. Станок и УП не проверены.",
            setup.cut.ap
        );
    }
    match setup.face.and_then(|index| part.faces.get(index)) {
        Some(face) if face.eligible => "Грань выбрана. Можно построить черновые проходы.".into(),
        Some(face) => format!("Грань доступна для осмотра. {}", face.reason),
        None => "Выберите верхнюю плоскую грань для построения проходов.".into(),
    }
}

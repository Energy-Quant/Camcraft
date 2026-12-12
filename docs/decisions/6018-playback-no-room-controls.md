# 6018: Pause and Stop when the playback card has no room

Chosen: when the room has no card, the view shows a bare strip at its
bottom right with Play or Pause and Stop. It uses the card's own buttons.
The strip stays inside the view: its top never rises over a strip above. The Issues pill sits bottom left and covered the strip there.

Dropped: pausing the playhead while no card is drawn. It leaves Stop
off screen, and the issue asks for on-screen control.

Not pinned: a harness click on the bare Stop did not reach the strip in
the test harness (the view's pointer path, not checked here). The test
asserts presence and labels only.


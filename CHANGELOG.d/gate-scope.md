# Gate scope for reviews

- A review that sets SKYBUILD_REVIEW_BASE runs only the gate steps of the languages that the change touched; a failing step runs the whole gate. The merge gate runs every step as before.

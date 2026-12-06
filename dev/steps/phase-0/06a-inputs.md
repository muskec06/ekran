# 06a — Input components and data binding

(Split from 06; Tabs and Modal moved to 06b.)

**Goal:** Forms that work: values bind to the data model and come back with the action.

**Read:** vendor spec sections on data binding and validation (grep); renderer module layout.

**Do**
- TextField, CheckBox, ChoicePicker, Slider, DateTimeInput.
- Two-way binding to the data model; the action result carries the bound values.
- Client-side validation as the spec defines it; invalid fields show the message and block submit.
- Keyboard: Tab order, Enter submits the default button.
- Snapshots for each component; interaction tests (type, toggle, submit) through the headless harness; rerun the gallery count.

**Done when:** check clean; a login-form and an order-form example round-trip their values in tests.

**Out of scope:** Tabs, Modal (06b); Table/Chart/Diff (Phase 1 dev catalog).

# Territory siege: first playable test

* **Author:** Alessandro Bruno
* **Status:** Implemented as a playable test; see [As built](#as-built) for what differs from the plan

## Overview

Two guilds test the full sequence on one territory already assigned to the defenders. The defenders build walls and gates on a fixed layout. The attackers breach the base in the first round, then try to break its crystal Core and claim it in the second. The test shortens the wait between rounds without changing the order of play or resetting the breach.

## The Problem

Building, fighting and claiming a base can each work on their own while the siege as a whole still fails. A wall might look broken but still block movement, or a team might destroy the Core and win without completing the claim. Testing the whole sequence with two guilds exposes those failures before the project adds guild banking, more territories or a building editor.

## Goals

- Both sides see the same walls, gates and open paths. The defenders build only on marked slots; the attackers use hammers to open a breach and reach the Core. Missing the first objective ends the siege. Succeeding unlocks the second round without transferring the base or restoring the breach.
- In round two, attackers break the Core with pickaxes. Defenders cannot repair it during that round. Players can activate any number of field banners across the battle, but each player receives at most three stacks. The buff reduces damage from other players and speeds up basic attacks, including hammer and pickaxe swings.
- An authorized attacker must keep their own field banner active while claiming the broken Core. An interrupted attempt does not consume it. A completed claim consumes only that player's banner, transfers the territory and surviving structures in their current condition, and gives the new owners control of the gates. If time runs out before a claim succeeds, the defenders keep the base.
- The test covers both outcomes: a successful defense and a successful transfer. Two prepared guilds and supplied equipment keep the result from depending on progression or market prices.

## Non-Goals

- Full guild management, guild chat, banking, or a finished guild panel. The test needs only guild membership and the permissions used by the siege.
- Neutral territory claims, relocation, alliances, territory income or upkeep.
- Free placement, layouts made by players, siege engines or additional building types.
- Final costs, building health, buff values or a live server schedule.

## Technical Plan

The main risk is inconsistent state: a player sees a hole that movement still
blocks, or a claim transfers the territory but consumes the wrong banner.
The host makes the final decision for each action. Clients show the resulting
state; they do not decide whether a wall broke or a claim succeeded.

```mermaid
flowchart TD
    A["Client requests build, hit, banner activation, or claim"]
    A --> B["Host checks side, permission, phase, range, and item"]
    B --> C["Territory rules update the accepted state"]
    C --> D["Movement and collision use the updated structures"]
    C --> E["Clients receive structure, banner, and objective changes"]
```

### Territory and world

- Add a territory rules component in `crates/rules/src/world/`. It holds the fixed
  plot, empty and occupied slots, structure health, owner, Core state, and
  current siege phase. It exposes explicit transitions for a failed breach,
  a successful breach, a destroyed Core, a completed claim, and a timeout.
- Integrate dynamic walls and gates with `crates/rules/src/world/grid.rs` and
  `crates/rules/src/world/pathfinding.rs`. Test `Map::is_walkable` and the
  actual movement path on both sides of a breach. Opening a route must update
  collision in the same simulation step as the structure change. Client
  rendering under `crates/client/src/render/` must use that same structure state.
- Use the existing combat path for hammer and pickaxe basic attacks, with
  explicit target and phase checks. Count active nearby friendly banner
  carriers, cap the result at three per recipient, and apply it to incoming
  player damage and basic attack timing. The claim checks the claimant's
  own active aura, not a buff received from another player.

### Client and host contract

Extend `crates/rules/src/net.rs` and the existing action conventions in
`crates/rules/src/actors/player/mod.rs`. Requests identify the slot or target
and action; they do not carry a trusted side, amount of damage, or elapsed
claim time. Host messages must let a client joining mid-round see the current
plot and phase, and let connected clients see later changes. The test only
needs enough UI to place a piece, see the active phase and Core state, and
identify claim progress and banner stacks.

Resolve a completed claim as one host transition: validate that the contest
is still open and that the claimant still meets the requirements, consume that
claimant's banner, end the aura, transfer ownership and gate access, and close
the contest. Earlier damage to structures remains. A timeout or interrupted
claim does not transfer ownership or consume a banner.

### Saved territory ownership

The server saves which guild owns the territory through the storage path in
`crates/server/src/storage.rs`. After a completed conquest and a restart, the
winner must still own the territory. If the server stops during a round,
restart the playtest manually; the server does not recover or reschedule the
interrupted round. The two prepared guilds and accelerated schedule still
apply to the test.

### Proof for the first test

First prove that building a wall blocks movement and breaking it opens a route
for two clients, including a client joining after the break. Then run one failed
siege and one successful two-round siege. In the successful run, try to claim
with a borrowed aura, interrupt a valid claim, and finally complete it. Check
that only the successful claimant loses a banner, the owner and gate access
change together, and no existing structure is healed or rebuilt by the transfer.
Restart the server after the successful claim and check that it still reports
the winner as owner.

## As built

The plan below is kept as it was approved. The code differs from it here:

- What characters do on the plot (guilds, banners, blows, claims, chat commands)
  is in `crates/rules/src/siege/`; `crates/rules/src/world/territory.rs` keeps
  only the state of the territory and its transitions. The attack code in
  `combat/` is not used for blows: structures are not characters.
- A wall is written in the tiles of the map, so movement, paths and drawing read
  the same thing. A gate is closed to everybody: a member of the owner guild
  goes through it with a click.
- The hammer is the mallet that already existed. Members of one guild are never
  enemies.
- The migration is `0011_territories.sql`. It also stores the guild and rank of
  each character.
- **A conquest is shown at once and saved right after**, in one transaction with
  the bag of the claimant. If the save is refused the server stops, and the
  database still has the previous owner. The plan wanted the save first.
- Pieces are saved when they are built, when they fall and at the end of a siege.
  The health taken by single blows is saved when the server closes.
- Preparation and interval last 60 seconds, each round 5 minutes, the claim 20
  seconds.

To try it, start a server with `DRAGO_TEST_COMMANDS=1` and write in the chat:

| Command | What it does |
|---|---|
| `/assedio lupi` or `/assedio corvi` | Joins a side of the test as its leader; add `recluta` for a member without permissions, `/assedio esci` to leave |
| `/assedio kit` | Gives banner, tools and materials |
| `/assedio vai` | Goes to the territory, south of the city |
| `/assedio reset` | Puts the territory back as it was at the start |

## Alternatives Considered

| Alternative | What it offers | Why it is not in this test |
|---|---|---|
| Build anywhere on the world map | Each guild can pick its own location and layout. | Rejected by author for this test: checked plots keep walls off shared paths. Free placement would require checking routes whenever a wall is added. |
| Pick one free-placement site per region | Limits the number of bases without prescribing the site. | Rejected by author for this test: it requires defining regions and checking terrain and spacing before the first siege can be played. |
| Keep territory ownership only in memory | A fresh server process starts the test from the same setup. | Rejected by author: a completed conquest must survive a server restart. A repeatable test setup does not require discarding saved ownership on every launch. |
| Make the Core break the final action | Ends the fight as soon as the crystal falls. | Rejected by author: the attackers must still claim the territory using an active field banner, giving the defenders a chance to interrupt after the Core falls. |
| Start with rams and catapults | Adds more ways to attack structures and more jobs for attackers. | Deferred by author: hammers and pickaxes cover the first siege without requiring separate deployment, operation and targeting rules. |

## Detailed Implementation

This is the plan as approved; [As built](#as-built) lists the differences. New
paths are marked **new**.
The first playable checkpoint is a wall that blocks movement, then opens a
route when broken. The second is a complete siege. The final check is that
the winner still owns the territory after restarting the server.

1. **Define the test plot and its rules.**
   - **New** [`crates/rules/src/world/territory.rs`](../../crates/rules/src/world/territory.rs):
     define one fixed plot with wall and gate slots, an immovable Core, a stable
     territory identifier, and its defending and attacking guild identifiers.
     Use prepared membership and permissions for the test rather than building
     guild administration. Keep phase, deadline, and claim progress on the host.
     Model the sequence as preparation → breach → between rounds → Core battle
     → claim or defense. A failed breach skips the second round. The Core is
     protected in the first round and cannot be repaired during the second.
     Keep the accelerated test clock separate from normal scheduling.
   - [`crates/rules/src/world/mod.rs`](../../crates/rules/src/world/mod.rs):
     register the plot rules and their update systems.
2. **Make construction and breaches affect movement.**
   - [`crates/rules/src/world/grid.rs`](../../crates/rules/src/world/grid.rs):
     add current structure occupancy to the queries used by movement. Placing
     a wall adds a blocker and breaking it removes that blocker in the same
     simulation step. A gate uses the current owner's access rules. Reject
     mismatched or occupied slots, placements on players, missing materials,
     and construction from the first round until the siege ends.
   - [`crates/rules/src/world/pathfinding.rs`](../../crates/rules/src/world/pathfinding.rs):
     check that existing routes respect a new blocker and that a new route can
     use a breach. Reuse the grid query rather than tracking a second list of walls.
   - [`crates/rules/src/items/inventory.rs`](../../crates/rules/src/items/inventory.rs):
     use inventory transactions for materials and banner checks. A rejected
     placement or interrupted claim must not remove an item.
3. **Connect attacks, banners, and the claim.**
   - [`crates/rules/src/combat/attack.rs`](../../crates/rules/src/combat/attack.rs):
     check basic attack reach and the equipped item. Accept a hammer on allowed
     wall or gate slots and a pickaxe on the Core only in the decisive round.
     Reject structural damage from other guilds and outside the permitted window.
   - [`crates/rules/src/combat/stats.rs`](../../crates/rules/src/combat/stats.rs)
     and [`crates/rules/src/combat/damage.rs`](../../crates/rules/src/combat/damage.rs):
     apply the host-calculated banner stack count to basic attack timing and
     incoming player damage, not damage per hit or spell cooldowns. Each active
     carrier counts once; receivers stop gaining stacks at three.
   - [`crates/rules/src/world/territory.rs`](../../crates/rules/src/world/territory.rs):
     after the Core falls, allow an authorized attacker with their own active
     aura to start a claim. Use 20 seconds as the initial test value. Movement,
     hostile damage, aura loss, or expiry of the round interrupts it. Only a
     completed claim can transfer the plot; it cannot recreate destroyed pieces.
4. **Send and show the same state to both players.**
   - [`crates/rules/src/actors/player/mod.rs`](../../crates/rules/src/actors/player/mod.rs)
     and [`crates/rules/src/net.rs`](../../crates/rules/src/net.rs):
     carry build, banner and claim requests by action and target, with no
     client-supplied authority or damage. Send the full plot state to a joining
     client and subsequent accepted changes to connected clients.
   - [`crates/client/src/online.rs`](../../crates/client/src/online.rs) and
     [`crates/client/src/input.rs`](../../crates/client/src/input.rs):
     apply the received state and let players select slots, target structures,
     and initiate test actions.
   - [`crates/client/src/render/mod.rs`](../../crates/client/src/render/mod.rs) and
     **new** [`crates/client/src/render/territory.rs`](../../crates/client/src/render/territory.rs):
     show the structure or breach, gate state, nearby banner auras, stack
     count, and Core health, protection and claim progress. Reuse prototype
     visuals; this test does not require final art.
5. **Save the outcome before announcing a conquest.**
   - **New** [`crates/server/migrations/0011_territories.sql`](../../crates/server/migrations/0011_territories.sql):
     store a record keyed by stable territory identifier with the owner's
     guild identifier and surviving structure state, including health. Do not
     rely on a live entity identifier for ownership.
   - [`crates/server/src/storage.rs`](../../crates/server/src/storage.rs) and
     [`crates/server/src/lib.rs`](../../crates/server/src/lib.rs):
     load the saved plot when the host starts. Deliver a successful claim only
     after saving the ownership change, inherited structures and banner
     removal together. While a save is pending, do not accept a second
     completion. On failure, leave ownership and inventory unchanged and
     report the failure. A restart during an active round is not a successful
     claim; the first test does not resume a partially played round.
6. **Verify the playtest and persistence.**
   - **New** [`crates/rules/tests/territory.rs`](../../crates/rules/tests/territory.rs):
     exercise the two rounds, rejected building and damage, stack cap, claim
     interruption, timeout and ownership transfer.
   - [`crates/server/tests/storage.rs`](../../crates/server/tests/storage.rs):
     reload a completed conquest and check owner, structure state and banner
     removal. Check that a failed save does not leave a partial conquest.
   - **New** [`crates/client/tests/online/territory.rs`](../../crates/client/tests/online/territory.rs)
     and [`crates/client/tests/online/main.rs`](../../crates/client/tests/online/main.rs):
     register a two-client test for a new wall, its breach, and a client
     joining after the break. Then run the full scenario in game with two
     clients to check that each side can read the objectives and that the
     winner keeps the base after a server restart.

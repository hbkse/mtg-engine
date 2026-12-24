use crate::helpers::*;
use crate::ids::FIFTY_FEET_OF_ROPE;
use mtg_engine_core::ability::{Ability, Cost, Restriction};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Fifty Feet of Rope: Climb Over — {T}: Target Wall can't block this turn.
// Tie Up — {3}, {T}: Target creature doesn't untap during its controller's next untap step.
// Rappel Down — {4}, {T}: Venture into the dungeon. Activate only as a sorcery. (Enter the first room or advance to the next room.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(FIFTY_FEET_OF_ROPE, "Fifty Feet of Rope", "{1}")
        .with_ability(
            Ability::activated(
                vec![Cost::Tap],
                vec![TargetSpec::object(ObjectFilter::creature().subtype("Wall"))],
                Effect::restrict(Objects::Target(0), Restriction::CantBlock),
            )
            .with_text("Climb Over — {T}: Target Wall can't block this turn."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{3}"), Cost::Tap],
                vec![TargetSpec::creature()],
                Effect::doesnt_untap_during_next_untap_step(Objects::Target(0), None),
            )
            .with_text("Tie Up — {3}, {T}: Target creature doesn't untap during its controller's next untap step."),
        )
        .with_ability(
            Ability::activated_sorcery(vec![mana("{4}"), Cost::Tap], vec![], Effect::venture())
                .with_text("Rappel Down — {4}, {T}: Venture into the dungeon. Activate only as a sorcery."),
        )
}

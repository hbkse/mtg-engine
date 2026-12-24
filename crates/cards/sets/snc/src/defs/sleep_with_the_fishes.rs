use crate::helpers::*;
use crate::ids::SLEEP_WITH_THE_FISHES;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Sleep with the Fishes: Enchant creature
// When this Aura enters, tap enchanted creature and you create a 1/1 blue Fish creature token with "This token can't be blocked."
// Enchanted creature doesn't untap during its controller's untap step.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        SLEEP_WITH_THE_FISHES,
        "Sleep with the Fishes",
        "{2}{U}{U}",
        ObjectFilter::creature(),
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![],
            Effect::seq(vec![
                Effect::Tap(Objects::Attached),
                Effect::create_tokens(
                    token("snc", token_ids::FISH_1_1_BLUE_THIS_CREATURE_CANT_BE),
                    1,
                ),
            ]),
        )
        .with_text("When this Aura enters, tap enchanted creature and you create a 1/1 blue Fish creature token with \"This token can't be blocked.\""),
    )
    // Rule 502.3.
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached(),
        restriction: Restriction::DoesntUntap,
    }))
}

use crate::helpers::*;
use crate::ids::REDEMPTION_CHOIR;
use mtg_engine_core::ability::{Ability, Keyword::Lifelink, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{FilterZone, TargetSpec};

// Redemption Choir: Lifelink
// Coven — Whenever this creature enters or attacks, if you control three or more creatures with different powers, return target permanent card with mana value 3 or less from your graveyard to the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        REDEMPTION_CHOIR,
        "Redemption Choir",
        "{2}{W}{W}",
        &["Vampire", "Cleric"],
        3,
        3,
    )
    .with_keywords(&[Lifelink])
    .with_ability(
        Ability::triggered_if(
            Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::this_attacks()]),
            coven(),
            vec![TargetSpec::object(
                permanent_card(FilterZone::Graveyard)
                    .you_control()
                    .max_mana_value(3),
            )],
            Effect::put_onto_battlefield(Objects::Target(0)),
        )
        .with_text("Coven — Whenever this creature enters or attacks, if you control three or more creatures with different powers, return target permanent card with mana value 3 or less from your graveyard to the battlefield."),
    )
}

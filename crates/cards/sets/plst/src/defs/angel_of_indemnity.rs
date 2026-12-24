use crate::helpers::*;
use crate::ids::ANGEL_OF_INDEMNITY;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{FilterZone, TargetSpec};

// Angel of Indemnity: Flying, lifelink
// When this creature enters, return target permanent card with mana value 4 or less from your graveyard to the battlefield.
// Encore {6}{W}{W} ({6}{W}{W}, Exile this card from your graveyard: For each opponent, create a token copy that attacks that opponent this turn if able. They gain haste. Sacrifice them at the beginning of the next end step. Activate only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ANGEL_OF_INDEMNITY,
        "Angel of Indemnity",
        "{5}{W}",
        &["Angel", "Warrior"],
        5,
        5,
    )
    .with_keywords(&[Keyword::Flying, Keyword::Lifelink])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(
                permanent_card(FilterZone::Graveyard)
                    .you_control()
                    .max_mana_value(4),
            )],
            Effect::put_onto_battlefield(Objects::Target(0)),
        )
        .with_text("When this creature enters, return target permanent card with mana value 4 or less from your graveyard to the battlefield."),
    )
    .with_ability(Ability::encore("{6}{W}{W}"))
}

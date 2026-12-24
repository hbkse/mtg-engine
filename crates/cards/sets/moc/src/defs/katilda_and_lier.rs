use crate::helpers::*;
use crate::ids::KATILDA_AND_LIER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Katilda and Lier: Whenever you cast a Human spell, target instant or sorcery card in your graveyard gains flashback until end of turn. The flashback cost is equal to its mana cost. (You may cast that card from your graveyard for its flashback cost. Then exile it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KATILDA_AND_LIER,
        "Katilda and Lier",
        "{G}{W}{U}",
        &["Human"],
        3,
        3,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::you_cast(ObjectFilter::spell().subtype("Human")),
            vec![TargetSpec::object(instant_or_sorcery_in_your_graveyard())],
            Effect::GainFlashbackForManaCost {
                what: Objects::Target(0),
            },
        )
        .with_text("Whenever you cast a Human spell, target instant or sorcery card in your graveyard gains flashback until end of turn. The flashback cost is equal to its mana cost."),
    )
}

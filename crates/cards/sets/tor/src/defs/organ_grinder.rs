use crate::helpers::*;
use crate::ids::ORGAN_GRINDER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Organ Grinder: {T}, Exile three cards from your graveyard: Target player loses 3 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ORGAN_GRINDER, "Organ Grinder", "{2}{B}", &["Zombie"], 3, 1)
        .with_ability(
            Ability::activated(
                vec![
                    Cost::Tap,
                    Cost::exile_cards(ObjectFilter::card_in_graveyard().you_own(), 3),
                ],
                vec![TargetSpec::player()],
                lose(3, PlayerRef::Target(0)),
            )
            .with_text("{T}, Exile three cards from your graveyard: Target player loses 3 life."),
        )
}

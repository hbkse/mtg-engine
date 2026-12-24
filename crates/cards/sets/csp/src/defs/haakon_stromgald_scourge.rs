use crate::helpers::*;
use crate::ids::HAAKON_STROMGALD_SCOURGE;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Objects, PlayerRef};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Haakon, Stromgald Scourge: You may cast this card from your graveyard, but not from anywhere else.
// As long as Haakon is on the battlefield, you may cast Knight spells from your graveyard.
// When Haakon dies, you lose 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HAAKON_STROMGALD_SCOURGE,
        "Haakon, Stromgald Scourge",
        "{1}{B}{B}",
        &["Zombie", "Knight"],
        3,
        3,
    )
    .legendary()
    .with_ability(Ability::may_cast_this_from(FilterZone::Graveyard))
    // Rule 601.3: not from anywhere else; judged while the card is still
    // where it's cast from.
    .with_ability(Ability::CastOnly(Condition::Matches {
        what: Objects::This,
        filter: ObjectFilter::card_in_graveyard(),
    }))
    .with_ability(Ability::Static(StaticAbility::MayPlay {
        exiled_instead_of_graveyard: false,
        filter: ObjectFilter::card_in_graveyard()
            .you_own()
            .subtype("Knight"),
        cast_only: true,
        free: false,
        once_per_type: false,
        condition: None,
        additional_costs: vec![],
        life_for_mana_value: false,
    }))
    .with_ability(
        Ability::triggered(Trigger::this_dies(), vec![], lose(2, PlayerRef::Controller))
            .with_text("When Haakon dies, you lose 2 life."),
    )
}

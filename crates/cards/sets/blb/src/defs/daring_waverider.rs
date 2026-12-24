use crate::helpers::*;
use crate::ids::DARING_WAVERIDER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Daring Waverider: When this creature enters, you may cast target instant or sorcery card with mana value 4 or less from your graveyard without paying its mana cost. If that spell would be put into your graveyard, exile it instead.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DARING_WAVERIDER,
        "Daring Waverider",
        "{4}{U}{U}",
        &["Otter", "Wizard"],
        4,
        4,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(
                instant_or_sorcery_in_your_graveyard().max_mana_value(4),
            )],
            Effect::CastIfAble {
less: 0,
                any_mana: false,
                transformed: false,
                face_down: false,
                spell_max_mana_value: None,
                spells: None,
                what: Objects::Target(0),
                player: PlayerRef::Controller,
                free: true,
                optional: true,
                exiled_instead_of_graveyard: true,
                cost: None,
            },
        )
        .with_text("When this creature enters, you may cast target instant or sorcery card with mana value 4 or less from your graveyard without paying its mana cost. If that spell would be put into your graveyard, exile it instead."),
    )
}

use crate::helpers::*;
use crate::ids::OMNISPELL_ADEPT;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Omnispell Adept: {2}{U}, {T}: You may cast an instant or sorcery spell from your hand without paying its mana cost.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        OMNISPELL_ADEPT,
        "Omnispell Adept",
        "{4}{U}",
        &["Human", "Wizard"],
        3,
        4,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{2}{U}"), Cost::Tap],
            vec![],
            Effect::CastIfAble {
less: 0,
                what: Objects::Matching(
                    ObjectFilter::card_in_hand()
                        .you_own()
                        .any_type(&[
                            mtg_engine_core::card::CardType::Instant,
                            mtg_engine_core::card::CardType::Sorcery,
                        ]),
                ),
                player: PlayerRef::Controller,
                free: true,
                optional: true,
                exiled_instead_of_graveyard: false,
                cost: None,
                any_mana: false,
                transformed: false,
                face_down: false,
                spell_max_mana_value: None,
                spells: None,
            },
        )
        .with_text("{2}{U}, {T}: You may cast an instant or sorcery spell from your hand without paying its mana cost."),
    )
}

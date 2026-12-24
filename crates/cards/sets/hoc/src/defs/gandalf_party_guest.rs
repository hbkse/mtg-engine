use crate::helpers::*;
use crate::ids::GANDALF_PARTY_GUEST;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Gandalf, Party Guest: At the beginning of combat on your turn, you may cast an instant or sorcery spell with mana value X or less from your hand without paying its mana cost, where X is twice the number of legendary Wizards you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GANDALF_PARTY_GUEST,
        "Gandalf, Party Guest",
        "{1}{U}{R}{W}",
        &["Avatar", "Wizard"],
        3,
        4,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::BeginningOfCombat, Who::You),
            vec![],
            // The spell's type and mana value are judged as it's cast
            // (601.3, 716.3), not the card's.
            Effect::CastIfAble {
                less: 0,
                what: Objects::Matching(ObjectFilter::card_in_hand().you_own()),
                player: PlayerRef::Controller,
                free: true,
                optional: true,
                exiled_instead_of_graveyard: false,
                cost: None,
                any_mana: false,
                transformed: false,
                face_down: false,
                spell_max_mana_value: Some(Amount::Scaled(
                    Box::new(count(
                        ObjectFilter::permanent()
                            .supertype(Supertype::Legendary)
                            .subtype("Wizard")
                            .you_control(),
                    )),
                    2,
                )),
                spells: Some(instant_or_sorcery_spell()),
            },
        )
        .with_text("At the beginning of combat on your turn, you may cast an instant or sorcery spell with mana value X or less from your hand without paying its mana cost, where X is twice the number of legendary Wizards you control."),
    )
}

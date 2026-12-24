use crate::ids::QUISTIS_TREPE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Quistis Trepe: Blue Magic — When Quistis Trepe enters, you may cast target instant or sorcery card from a graveyard, and mana of any type can be spent to cast that spell. If that spell would be put into a graveyard, exile it instead.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        QUISTIS_TREPE,
        "Quistis Trepe",
        "{2}{U}",
        &["Human", "Wizard"],
        2,
        2,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard().any_type(&[CardType::Instant, CardType::Sorcery]),
            )],
            Effect::CastIfAble {
less: 0,
                what: Objects::Target(0),
                player: PlayerRef::Controller,
                free: false,
                optional: true,
                // Rules 614.1a / 400.7h.
                exiled_instead_of_graveyard: true,
                cost: None,
                // Rules 608.2g / 609.4b.
                any_mana: true,
                transformed: false,
                face_down: false,
                spell_max_mana_value: None,
                spells: None,
            },
        )
        .with_text("Blue Magic — When Quistis Trepe enters, you may cast target instant or sorcery card from a graveyard, and mana of any type can be spent to cast that spell. If that spell would be put into a graveyard, exile it instead."),
    )
}

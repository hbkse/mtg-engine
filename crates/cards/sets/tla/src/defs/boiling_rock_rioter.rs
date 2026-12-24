use crate::ids::BOILING_ROCK_RIOTER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Boiling Rock Rioter: Firebending 1 (Whenever this creature attacks, add {R}. This mana lasts until end of combat.)
// Tap an untapped Ally you control: Exile target card from a graveyard.
// Whenever this creature attacks, you may cast an Ally spell from among cards you own exiled with this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BOILING_ROCK_RIOTER,
        "Boiling Rock Rioter",
        "{2}{B}",
        &["Human", "Rogue", "Ally"],
        3,
        3,
    )
    .with_ability(Ability::firebending(1))
    // Rule 607.2a: the two abilities are linked through the cards
    // exiled with this creature.
    .with_ability(
        Ability::activated(
            vec![Cost::tap_matching(ObjectFilter::permanent().subtype("Ally").you_control(), 1)],
            vec![TargetSpec::object(ObjectFilter::card_in_graveyard())],
            Effect::ExileWithSource(Objects::Target(0)),
        )
        .with_text("Tap an untapped Ally you control: Exile target card from a graveyard."),
    )
    .with_ability(
        Ability::when_attacks(Effect::seq(vec![
            Effect::ChooseObjects { add_to_chosen: false,
                chooser: PlayerRef::Controller,
                filter: ObjectFilter::card_in_exile()
                    .exiled_with_source()
                    .you_own()
                    .subtype("Ally"),
                count: mtg_engine_core::effect::Amount::Fixed(1),
                per_type: false,
                up_to: true,
                together: vec![],
            }.named("chosen"),
            // Rule 608.2g: cast while the ability resolves, paying its costs.
            Effect::CastIfAble {
less: 0,
                any_mana: false,
                transformed: false,
                face_down: false,
                spell_max_mana_value: None,
                spells: None,
                what: Objects::named("chosen"),
                player: PlayerRef::Controller,
                free: false,
                optional: true,
                exiled_instead_of_graveyard: false,
                cost: None,
            },
        ]))
        .with_text("Whenever this creature attacks, you may cast an Ally spell from among cards you own exiled with this creature."),
    )
}

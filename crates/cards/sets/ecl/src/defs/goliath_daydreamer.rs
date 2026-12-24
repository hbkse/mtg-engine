use crate::helpers::*;
use crate::ids::GOLIATH_DAYDREAMER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Goliath Daydreamer: Whenever you cast an instant or sorcery spell from your hand, exile that card with a dream counter on it instead of putting it into your graveyard as it resolves.
// Whenever this creature attacks, you may cast a spell from among cards you own in exile with dream counters on them without paying its mana cost.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GOLIATH_DAYDREAMER,
        "Goliath Daydreamer",
        "{2}{R}{R}",
        &["Giant", "Wizard"],
        4,
        4,
    )
    .with_ability(
        // Rules 608.2n / 614.1a.
        Ability::triggered(
            Trigger::you_cast(instant_or_sorcery_spell().cast_from_hand()),
            vec![],
            Effect::ExileAsItResolves {
                spells: Objects::Triggering,
                counters: vec![(named("dream"), 1)],
                plotted: false,
                optional: false,
                if_you_do: None,
            },
        )
        .with_text("Whenever you cast an instant or sorcery spell from your hand, exile that card with a dream counter on it instead of putting it into your graveyard as it resolves."),
    )
    .with_ability(
        // Rule 608.2g: cast while the ability resolves.
        Ability::when_attacks(Effect::seq(vec![
            Effect::ChooseObjects {
                add_to_chosen: false,
                chooser: PlayerRef::Controller,
                filter: ObjectFilter::card_in_exile()
                    .you_own()
                    .not_type(Land)
                    .with_counter(named("dream")),
                count: Amount::Fixed(1),
                per_type: false,
                up_to: true,
                together: vec![],
            }.named("chosen"),
            Effect::CastIfAble {
less: 0,
                any_mana: false,
                transformed: false,
                face_down: false,
                spell_max_mana_value: None,
                spells: None,
                what: Objects::named("chosen"),
                player: PlayerRef::Controller,
                free: true,
                optional: true,
                exiled_instead_of_graveyard: false,
                cost: None,
            },
        ]))
        .with_text("Whenever this creature attacks, you may cast a spell from among cards you own in exile with dream counters on them without paying its mana cost."),
    )
}

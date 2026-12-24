use crate::ids::BENTHIC_ANOMALY;
use mtg_engine_core::ability::{Ability, CopyExceptions, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Aggregate, Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Benthic Anomaly: Devoid (This card has no color.)
// When you cast this spell, for each opponent, choose a creature that player controls. Create a token that's a copy of one of those creatures, except its power is equal to the total power of those creatures, its toughness is equal to the total toughness of those creatures, and it's a colorless Eldrazi creature.
pub fn card() -> CardDefinition {
    let total = |what| Amount::Aggregate {
        over: Objects::named("chosen"),
        what,
    };
    CardDefinition::creature(
        BENTHIC_ANOMALY,
        "Benthic Anomaly",
        "{6}{U}",
        &["Eldrazi", "Serpent"],
        7,
        8,
    )
    .devoid()
    .with_ability(
        Ability::triggered(
            Trigger::you_cast_this_spell(),
            vec![],
            Effect::seq(vec![
                // With one opponent, one creature: "one of those creatures"
                // is it.
                Effect::ChooseObjects {
                    chooser: PlayerRef::Controller,
                    filter: ObjectFilter::creature().opponent_controls(),
                    count: Amount::Fixed(1),
                    add_to_chosen: false,
                    per_type: false,
                    up_to: false,
                    together: vec![],
                }
                .named("chosen"),
                Effect::CreateTokenCopies {
                    of: Objects::named("chosen"),
                    count: Amount::Fixed(1),
                    extra: vec![],
                    extra_subtypes: vec![],
                    player: None,
                    // Rules 707.9b / 608.2h: its power and toughness now.
                    except: CopyExceptions {
                        power_toughness_amounts: Some(Box::new((
                            total(Aggregate::TotalPower),
                            total(Aggregate::TotalToughness),
                        ))),
                        set_types: Some(vec![CardType::Creature]),
                        set_subtypes: Some(vec!["Eldrazi".to_string()]),
                        set_colors: Some(vec![]),
                        ..CopyExceptions::default()
                    },
                    tapped: false,
 attached_to: None,
},
            ]),
        )
        .with_text("When you cast this spell, for each opponent, choose a creature that player controls. Create a token that's a copy of one of those creatures, except its power is equal to the total power of those creatures, its toughness is equal to the total toughness of those creatures, and it's a colorless Eldrazi creature."),
    )
}

use crate::helpers::*;
use crate::ids::SHILGENGAR_SIRE_OF_FAMINE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::*;

// Shilgengar, Sire of Famine: Flying
// Sacrifice another creature: Create a Blood token. If you sacrificed an Angel this way, create a number of Blood tokens equal to its toughness instead.
// {W/B}{W/B}{W/B}, Sacrifice six Blood tokens: Return each creature card from your graveyard to the battlefield with a finality counter on it. Those creatures are Vampires in addition to their other types.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SHILGENGAR_SIRE_OF_FAMINE, "Shilgengar, Sire of Famine", "{3}{B}{B}", &["Elder", "Demon"], 6, 6)
        .legendary()
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::activated(
                vec![Cost::SacrificeMatching(creatures_you_control().other())],
                vec![],
                // The sacrificed creature as it last existed (608.2h).
                Effect::if_else(
                    Condition::Matches {
                        what: Objects::PermanentsPaidForCost,
                        filter: ObjectFilter::in_zone(FilterZone::Any).subtype("Angel"),
                    },
                    create_blood(Amount::Quantity {
                        of: Objects::PermanentsPaidForCost,
                        what: Quantity::Toughness,
                    }),
                    create_blood(Amount::Fixed(1)),
                ),
            )
            .with_text("Sacrifice another creature: Create a Blood token. If you sacrificed an Angel this way, create a number of Blood tokens equal to its toughness instead."),
        )
        .with_ability(
            Ability::activated(
                vec![
                    mana("{W/B}{W/B}{W/B}"),
                    Cost::sacrifice_permanents(blood_tokens_you_control(), 6, vec![]),
                ],
                vec![],
                Effect::seq(vec![
                    Effect::PutOntoBattlefield {
                        what: Objects::Matching(creature_card_in_your_graveyard()),
                        owner_controls: false,
                        under: None,
                        attached_to: None,
                        tapped: false,
                        counters: vec![(CounterKind::finality(), Amount::Fixed(1))],
                    }
                    .named("returned"),
                    Effect::Continuous {
                        what: Objects::named("returned"),
                        kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                            add_subtypes: strings(&["Vampire"]),
                            ..Default::default()
                        }),
                        until_end_of_turn: false,
                    },
                ]),
            )
            .with_text("{W/B}{W/B}{W/B}, Sacrifice six Blood tokens: Return each creature card from your graveyard to the battlefield with a finality counter on it. Those creatures are Vampires in addition to their other types."),
        )
}

use crate::helpers::*;
use crate::ids::MIND_ROOTS;
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::FilterZone;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Mind Roots: Target player discards two cards. Put up to one land card discarded this way onto the battlefield tapped under your control.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(MIND_ROOTS, "Mind Roots", "{1}{B}{G}").spell(
        vec![TargetSpec::player()],
        {
            let discarded_land = ObjectFilter::in_zone(FilterZone::Any)
                .with_type(Land)
                .among(Objects::named("discarded"));
            Effect::seq(vec![
                Effect::Discard {
                    player: PlayerRef::Target(0),
                    count: Some(Amount::Fixed(2)),
                }
                .named("discarded"),
                Effect::when(
                    Condition::AmountAtLeast {
                        amount: count(discarded_land.clone()),
                        n: 1,
                    },
                    Effect::Optional {
                        effect: Box::new(Effect::seq(vec![
                            Effect::ChooseObjects {
                                chooser: PlayerRef::Controller,
                                filter: discarded_land,
                                count: Amount::Fixed(1),
                                add_to_chosen: false,
                                per_type: false,
                                up_to: false,
                                together: vec![],
                            }
                            .named("chosen"),
                            Effect::PutOntoBattlefield {
                                what: Objects::named("chosen"),
                                owner_controls: false,
                                under: None,
                                attached_to: None,
                                tapped: true,
                                counters: vec![],
                            },
                        ])),
                    },
                ),
            ])
        },
    )
}

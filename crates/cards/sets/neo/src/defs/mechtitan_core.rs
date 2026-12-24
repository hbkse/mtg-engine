use crate::helpers::*;
use crate::ids::MECHTITAN_CORE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::{ObjectFilter, Predicate, Together};

// Mechtitan Core: {5}, Exile this Vehicle and four other artifact creatures and/or Vehicles you control: Create Mechtitan, a legendary 10/10 Construct artifact creature token with flying, vigilance, trample, lifelink, and haste that's all colors. When that token leaves the battlefield, return all cards exiled with this Vehicle except this card to the battlefield tapped under their owners' control.
// Crew 2
pub fn card() -> CardDefinition {
    CardDefinition::artifact(MECHTITAN_CORE, "Mechtitan Core", "{2}")
        .with_subtypes(&["Vehicle"])
        .with_pt(2, 4)
        .with_ability(
            Ability::activated(
                vec![
                    Cost::Mana(cost("{5}")),
                    Cost::ExileThis,
                    // Rule 118.3: exactly four other artifact creatures
                    // and/or Vehicles you control.
                    Cost::ExileAnyNumber {
                        filter: ObjectFilter::permanent()
                            .you_control()
                            .other()
                            .any_of(vec![
                                ObjectFilter::creature()
                                    .with(Predicate::Type(vec![CardType::Artifact])),
                                ObjectFilter::permanent().subtype("Vehicle"),
                            ]),
                        together: vec![
                            Together::AtLeast(Amount::Fixed(4)),
                            Together::AtMost(Amount::Fixed(4)),
                        ],
                    },
                ],
                vec![],
                Effect::seq(vec![
                    Effect::create_tokens(token("neo", token_ids::MECHTITAN), 1).named("created"),
                    // Rules 603.6c / 603.7c: "that token" is the one just
                    // created, wherever it goes; the cards are those exiled
                    // for the cost (the Core itself isn't among them).
                    Effect::Delayed {
                        at: DelayedAt::LeavesBattlefield {
                            target: Objects::named("created"),
                            to_graveyard: true,
                            to_exile: true,
                            elsewhere: true,
                        },
                        effect: Box::new(Effect::PutOntoBattlefield {
                            what: Objects::ExiledForCost,
                            owner_controls: true,
                            under: None,
                            attached_to: None,
                            tapped: true,
                            counters: vec![],
                        }),
                        targets: vec![],
                        this_turn: false,
                    },
                ]),
            )
            .with_text("{5}, Exile this Vehicle and four other artifact creatures and/or Vehicles you control: Create Mechtitan, a legendary 10/10 Construct artifact creature token with flying, vigilance, trample, lifelink, and haste that's all colors. When that token leaves the battlefield, return all cards exiled with this Vehicle except this card to the battlefield tapped under their owners' control."),
        )
        .with_ability(Ability::crew(2))
}

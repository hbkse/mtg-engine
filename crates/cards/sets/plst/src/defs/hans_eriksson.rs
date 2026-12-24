use crate::ids::HANS_ERIKSSON;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Hans Eriksson: Whenever Hans Eriksson attacks, reveal the top card of your library. If it's a creature card, put it onto the battlefield tapped and attacking defending player or a planeswalker they control. Otherwise, put that card into your hand. When you put a creature card onto the battlefield this way, it fights Hans Eriksson.
pub fn card() -> CardDefinition {
    let top = || Objects::TopOfLibrary {
        of: PlayerRef::Controller,
        count: Box::new(Amount::Fixed(1)),
    };
    CardDefinition::creature(HANS_ERIKSSON, "Hans Eriksson", "{2}{R}{G}", &["Human", "Scout"], 1, 4)
    .legendary()
    .with_ability(
        Ability::when_attacks(Effect::seq(vec![
            Effect::Reveal(top()),
            Effect::if_else(
                Condition::Matches {
                    what: top(),
                    filter: ObjectFilter::card_in_library().with_type(CardType::Creature),
                },
                Effect::seq(vec![
                    Effect::PutOntoBattlefield {
                        what: top(),
                        owner_controls: false,
                        tapped: true,
                        counters: vec![],
                        under: None,
                        attached_to: None,
                    }
                    .named("entered"),
                    // Rule 508.4: its controller chooses which it attacks.
                    Effect::PutIntoCombatAttackingPlayerOrPlaneswalker {
                        what: Objects::named("entered"),
                        player: PlayerRef::DefendingPlayer,
                    },
                    // Rule 603.12: a reflexive triggered ability.
                    Effect::when(
                        Condition::AmountAtLeast {
                            amount: Amount::named("entered"),
                            n: 1,
                        },
                        Effect::ReflexiveTrigger {
                            targets: vec![],
                            effect: Box::new(Effect::Fight {
                                a: Objects::named("entered"),
                                b: Objects::This,
                            }),
                        },
                    ),
                ]),
                Effect::ReturnToHand(top()),
            ),
        ]))
        .with_text("Whenever Hans Eriksson attacks, reveal the top card of your library. If it's a creature card, put it onto the battlefield tapped and attacking defending player or a planeswalker they control. Otherwise, put that card into your hand. When you put a creature card onto the battlefield this way, it fights Hans Eriksson."),
    )
}

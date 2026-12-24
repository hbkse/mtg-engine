use crate::helpers::*;
use crate::ids::ISOLATED_WATCHTOWER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::*;
use mtg_engine_core::target::*;

// Isolated Watchtower: {T}: Add {C}.
// {2}, {T}: Scry 1, then you may reveal the top card of your library. If a basic land card is revealed this way, put it onto the battlefield tapped. Activate only if an opponent controls at least two more lands than you.
pub fn card() -> CardDefinition {
    let top = || Objects::TopOfLibrary {
        of: PlayerRef::Controller,
        count: Box::new(Amount::Fixed(1)),
    };
    let lands = || ObjectFilter::permanent().with_type(CardType::Land);
    CardDefinition::land(ISOLATED_WATCHTOWER, "Isolated Watchtower")
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(
            activated(
                vec![mana("{2}"), Cost::Tap],
                vec![],
                Effect::seq(vec![
                    Effect::scry(1),
                    Effect::Optional {
                        effect: Box::new(Effect::seq(vec![
                            Effect::Reveal(top()),
                            Effect::when(
                                Condition::Matches {
                                    what: top(),
                                    filter: ObjectFilter::basic_land_card_in_library(),
                                },
                                Effect::PutOntoBattlefield {
                                    what: top(),
                                    owner_controls: false,
                                    tapped: true,
                                    counters: vec![],
                                    under: None,
                                    attached_to: None,
                                },
                            ),
                        ])),
                    },
                ]),
                false,
                false,
                Some(Condition::AmountAtLeast {
                    amount: Amount::Minus(
                        Box::new(count(lands().opponent_controls())),
                        Box::new(count(lands().you_control())),
                    ),
                    n: 2,
                }),
            )
            .with_text("{2}, {T}: Scry 1, then you may reveal the top card of your library. If a basic land card is revealed this way, put it onto the battlefield tapped. Activate only if an opponent controls at least two more lands than you."),
        )
}

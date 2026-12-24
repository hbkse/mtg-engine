use crate::ids::AVENGERS_DISASSEMBLED;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, CardDestination, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Avengers Disassembled: Choose one or both —
// • Avengers Disassembled deals 3 damage to each creature.
// • Destroy target land. Its controller may search their library for a basic land card, put it onto the battlefield tapped, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(AVENGERS_DISASSEMBLED, "Avengers Disassembled", "{1}{R}{R}")
        .modal_choose(
            2,
            false,
            vec![
                (
                    vec![],
                    Effect::DealDamage {
                        from: Objects::This,
                        to: DamageTo::Each(ObjectFilter::creature()),
                        amount: Amount::Fixed(3),
                    },
                ),
                (
                    vec![TargetSpec::object(
                        ObjectFilter::permanent().with_type(CardType::Land),
                    )],
                    Effect::seq(vec![
                        Effect::Destroy(Objects::Target(0)),
                        Effect::ForEachPlayer {
                            players: PlayerRef::ControllerOfTarget(0),
                            effect: Box::new(Effect::Optional {
                                effect: Box::new(Effect::Search {
                                    shuffle: true,
                                    filter: ObjectFilter::basic_land_card_in_library(),
                                    max: Amount::Fixed(1),
                                    together: vec![],
                                    destination: CardDestination::BattlefieldTapped,
                                }),
                            }),
                        },
                    ]),
                ),
            ],
        )
        .choosing_at_least(1)
}

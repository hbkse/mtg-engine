use crate::ids::DIRE_STRAIN_RAMPAGE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, CardDestination, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Dire-Strain Rampage: Destroy target artifact, enchantment, or land. If a land was destroyed this way, its controller may search their library for up to two basic land cards, put them onto the battlefield tapped, then shuffle. Otherwise, its controller may search their library for a basic land card, put it onto the battlefield tapped, then shuffle.
// Flashback {3}{R}{G}
pub fn card() -> CardDefinition {
    let search = |n: i32| Effect::ForEachPlayer {
        players: PlayerRef::ControllerOfTarget(0),
        effect: Box::new(Effect::Optional {
            effect: Box::new(Effect::Search {
                shuffle: true,
                filter: ObjectFilter::basic_land_card_in_library(),
                max: Amount::Fixed(n),
                together: vec![],
                destination: CardDestination::BattlefieldTapped,
            }),
        }),
    };
    CardDefinition::sorcery(DIRE_STRAIN_RAMPAGE, "Dire-Strain Rampage", "{1}{R}{G}")
        .with_ability(Ability::flashback("{3}{R}{G}"))
        .spell(
            vec![TargetSpec::object(ObjectFilter::permanent().any_type(&[
                CardType::Artifact,
                CardType::Enchantment,
                CardType::Land,
            ]))],
            Effect::seq(vec![
                Effect::Destroy(Objects::Target(0)).named("destroyed"),
                Effect::if_else(
                    Condition::All(vec![
                        Condition::AmountAtLeast {
                            amount: Amount::named("destroyed"),
                            n: 1,
                        },
                        Condition::Matches {
                            what: Objects::Target(0),
                            filter: ObjectFilter::permanent().with_type(CardType::Land),
                        },
                    ]),
                    search(2),
                    search(1),
                ),
            ]),
        )
}

use crate::ids::LIFE_DEATH;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CharacteristicChanges, Effect, Objects, PlayerRef, Quantity,
};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Life // Death
// Life ({G}, Sorcery): All lands you control become 1/1 creatures until end of turn. They're still lands.
// Death ({1}{B}, Sorcery): Return target creature card from your graveyard to the battlefield. You lose life equal to its mana value.
pub fn card() -> CardDefinition {
    let id = LIFE_DEATH;
    CardDefinition::split_card(
        id.clone(),
        CardDefinition::sorcery(id.clone(), "Life", "{G}").spell(
            vec![],
            // Rule 611.2c: the lands you control as it resolves.
            Effect::Continuous {
                what: Objects::Matching(
                    ObjectFilter::permanent()
                        .with_type(CardType::Land)
                        .you_control(),
                ),
                kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                    add_types: vec![CardType::Creature],
                    set_base_pt: Some((1, 1)),
                    ..Default::default()
                }),
                until_end_of_turn: true,
            },
        ),
        CardDefinition::sorcery(id, "Death", "{1}{B}").spell(
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .you_own()
                    .with_type(CardType::Creature),
            )],
            Effect::seq(vec![
                Effect::PutOntoBattlefield {
                    what: Objects::Target(0),
                    owner_controls: true,
                    tapped: false,
                    counters: vec![],
                    under: None,
                    attached_to: None,
                },
                Effect::LoseLife {
                    player: PlayerRef::Controller,
                    amount: Amount::Quantity {
                        of: Objects::Target(0),
                        what: Quantity::CardManaValue,
                    },
                },
            ]),
        ),
    )
}

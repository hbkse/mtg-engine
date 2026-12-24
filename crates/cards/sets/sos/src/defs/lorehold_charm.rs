use crate::helpers::*;
use crate::ids::LOREHOLD_CHARM;
use mtg_engine_core::ability::Keyword::*;
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Lorehold Charm: Choose one —
// • Each opponent sacrifices a nontoken artifact of their choice.
// • Return target artifact or creature card with mana value 2 or less from your graveyard to the battlefield.
// • Creatures you control get +1/+1 and gain trample until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(LOREHOLD_CHARM, "Lorehold Charm", "{R}{W}").modal(vec![
        (
            vec![],
            Effect::PlayerSacrifices {
                player: PlayerRef::EachOpponent,
                filter: ObjectFilter::permanent().with_type(Artifact).token(false),
                count: Amount::Fixed(1),
            },
        ),
        (
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .any_type(&[Artifact, Creature])
                    .you_control()
                    .max_mana_value(2),
            )],
            Effect::PutOntoBattlefield {
                what: Objects::Target(0),
                owner_controls: false,
                under: None,
                attached_to: None,
                tapped: false,
                counters: vec![],
            },
        ),
        (
            vec![],
            Effect::seq(vec![
                Effect::Pump {
                    what: Objects::Matching(creatures_you_control()),
                    power: Amount::Fixed(1),
                    toughness: Amount::Fixed(1),
                },
                Effect::gain_keyword(Objects::Matching(creatures_you_control()), Trample),
            ]),
        ),
    ])
}

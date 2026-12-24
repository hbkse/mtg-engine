use crate::helpers::*;
use crate::ids::ROOTCAST_APPRENTICESHIP;
use crate::token_ids;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Rootcast Apprenticeship: Choose three. You may choose the same mode more than once.
// • Put two +1/+1 counters on target creature.
// • Create a token that's a copy of target token you control.
// • Target player creates a 1/1 green Squirrel creature token.
// • Target opponent sacrifices a nontoken artifact of their choice.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(ROOTCAST_APPRENTICESHIP, "Rootcast Apprenticeship", "{3}{G}")
        .modal_choose(
            3,
            true,
            vec![
                (
                    vec![TargetSpec::creature()],
                    put_counters(Objects::Target(0), CounterKind::PlusOnePlusOne, 2),
                ),
                (
                    vec![TargetSpec::object(
                        ObjectFilter::permanent().token(true).you_control(),
                    )],
                    token_copy(Objects::Target(0), Default::default()),
                ),
                (
                    vec![TargetSpec::player()],
                    Effect::create_tokens_for(
                        PlayerRef::Target(0),
                        token("blb", token_ids::SQUIRREL),
                        Amount::Fixed(1),
                    ),
                ),
                (
                    vec![TargetSpec::opponent()],
                    Effect::PlayerSacrifices {
                        player: PlayerRef::Target(0),
                        filter: ObjectFilter::permanent()
                            .with_type(CardType::Artifact)
                            .token(false),
                        count: Amount::Fixed(1),
                    },
                ),
            ],
        )
}

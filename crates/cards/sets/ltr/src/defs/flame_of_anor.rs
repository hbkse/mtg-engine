use crate::helpers::*;
use crate::ids::FLAME_OF_ANOR;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Flame of Anor: Choose one. If you control a Wizard as you cast this spell, you may choose two instead.
// • Target player draws two cards.
// • Destroy target artifact.
// • Flame of Anor deals 5 damage to target creature.
pub fn card() -> CardDefinition {
    CardDefinition::instant(FLAME_OF_ANOR, "Flame of Anor", "{1}{U}{R}")
        .modal(vec![
            (
                vec![TargetSpec::player()],
                Effect::DrawCards {
                    player: PlayerRef::Target(0),
                    count: Amount::Fixed(2),
                },
            ),
            (
                vec![TargetSpec::object(
                    ObjectFilter::permanent().with_type(CardType::Artifact),
                )],
                Effect::Destroy(Objects::Target(0)),
            ),
            (vec![TargetSpec::creature()], Effect::damage(5, 0)),
        ])
        // Rules 700.2d / 601.2b: judged as the modes are chosen, while the
        // spell is being cast.
        .choosing_more_if(
            you_control_one(ObjectFilter::permanent().subtype("Wizard")),
            1,
            2,
        )
}

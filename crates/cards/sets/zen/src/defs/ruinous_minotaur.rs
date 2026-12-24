use crate::ids::RUINOUS_MINOTAUR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Ruinous Minotaur: Whenever this creature deals damage to an opponent, sacrifice a land.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RUINOUS_MINOTAUR,
        "Ruinous Minotaur",
        "{1}{R}{R}",
        &["Minotaur", "Warrior"],
        5,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::deals_damage(
                ObjectFilter::attached_self(),
                None,
                DamageRecipient::Player(Who::Opponent),
            ),
            vec![],
            Effect::PlayerSacrifices {
                player: PlayerRef::Controller,
                filter: ObjectFilter::permanent().with_type(CardType::Land),
                count: Amount::Fixed(1),
            },
        )
        .with_text("Whenever this creature deals damage to an opponent, sacrifice a land."),
    )
}

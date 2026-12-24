use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef, That};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

/// A white Aura enchantment token named Contract with enchant creature and
/// "Whenever enchanted creature attacks, it gets +2/+0 until end of turn if
/// it's attacking one of your opponents. Otherwise, its controller loses 2
/// life."
pub fn token() -> CardDefinition {
    let mut token = CardDefinition::artifact_token("Contract", &["Aura"]);
    token.types = vec![CardType::Enchantment];
    token.colors = vec![Color::White];
    token
        .with_ability(Ability::Enchant(ObjectFilter::creature()))
        .with_ability(
            Ability::triggered(
                Trigger::attacks(ObjectFilter::attached()),
                vec![],
                Effect::if_else(
                    Condition::Matches {
                        what: Objects::Triggering,
                        filter: ObjectFilter::creature()
                            .attacking_player(ControllerFilter::Opponent),
                    },
                    Effect::pump(Objects::Triggering, 2, 0),
                    Effect::LoseLife {
                        player: PlayerRef::ControllerOf(That::Triggering),
                        amount: Amount::Fixed(2),
                    },
                ),
            )
            .with_text("Whenever enchanted creature attacks, it gets +2/+0 until end of turn if it's attacking one of your opponents. Otherwise, its controller loses 2 life."),
        )
}

use crate::helpers::*;
use crate::ids::ASHENMOOR_LIEGE;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Ashenmoor Liege: Other black creatures you control get +1/+1.
// Other red creatures you control get +1/+1.
// Whenever this creature becomes the target of a spell or ability an opponent controls, that player loses 4 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ASHENMOOR_LIEGE,
        "Ashenmoor Liege",
        "{1}{B/R}{B/R}{B/R}",
        &["Elemental", "Knight"],
        4,
        1,
    )
    .with_ability(Ability::anthem(
        creatures_you_control().color(Color::Black).other(),
        1,
        1,
    ))
    .with_ability(Ability::anthem(
        creatures_you_control().color(Color::Red).other(),
        1,
        1,
    ))
    .with_ability(
        Ability::triggered(
            Trigger::targeted(ObjectFilter::attached_self(), Who::Opponent),
            vec![],
            // Rides along: the spell or ability (0), its controller (1).
            Effect::LoseLife {
                player: PlayerRef::Triggering,
                amount: Amount::Fixed(4),
            },
        )
        .with_text("Whenever this creature becomes the target of a spell or ability an opponent controls, that player loses 4 life."),
    )
}

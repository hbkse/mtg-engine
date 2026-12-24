use crate::helpers::*;
use crate::ids::WOLFWILLOW_HAVEN;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect, PlayerRef, That};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::ObjectFilter;

// Wolfwillow Haven: Enchant land
// Whenever enchanted land is tapped for mana, its controller adds an additional {G}.
// {4}{G}, Sacrifice this Aura: Create a 2/2 green Wolf creature token. Activate only during your turn.
pub fn card() -> CardDefinition {
    let Ability::Activated(wolf) = Ability::activated(
        vec![mana("{4}{G}"), Cost::SacrificeThis],
        vec![],
        Effect::create_tokens(token("thb", token_ids::WOLF_2_2_GREEN), 1),
    )
    .with_text("{4}{G}, Sacrifice this Aura: Create a 2/2 green Wolf creature token. Activate only during your turn.") else {
        unreachable!()
    };
    CardDefinition::aura(
        WOLFWILLOW_HAVEN,
        "Wolfwillow Haven",
        "{1}{G}",
        ObjectFilter::permanent().with_type(CardType::Land),
    )
    .with_ability(
        // Rule 605.1b: a triggered mana ability; "its controller" is the
        // land's.
        Ability::triggered(
            Trigger::TappedForMana(ObjectFilter::attached()),
            vec![],
            Effect::ForEachPlayer {
                players: PlayerRef::ControllerOf(That::Triggering),
                effect: Box::new(Effect::add_mana(ManaType::Green)),
            },
        )
        .with_text(
            "Whenever enchanted land is tapped for mana, its controller adds an additional {G}.",
        ),
    )
    .with_ability(Ability::Activated(
        mtg_engine_core::ability::ActivatedAbility {
            condition: Some(Condition::YourTurn),
            ..wolf
        },
    ))
}

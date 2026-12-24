use crate::ids::WILD_GROWTH;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, PlayerRef, That};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::ObjectFilter;

// Wild Growth: Enchant land. Whenever enchanted land is tapped for mana, its controller adds an additional {G}.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        WILD_GROWTH,
        "Wild Growth",
        "{G}",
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
}

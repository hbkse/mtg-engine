use crate::ids::HOMING_SLIVER;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Homing Sliver: Each Sliver card in each player's hand has slivercycling {3}.
// Slivercycling {3} ({3}, Discard this card: Search your library for a Sliver card, reveal it, put it into your hand, then shuffle.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(HOMING_SLIVER, "Homing Sliver", "{2}{R}", &["Sliver"], 2, 2)
        .with_ability(Ability::Static(StaticAbility::GrantAbility {
            filter: ObjectFilter::card_in_hand().subtype("Sliver"),
            ability: Box::new(Ability::typecycling("Sliver", "{3}")),
        }))
        .with_ability(Ability::typecycling("Sliver", "{3}"))
}

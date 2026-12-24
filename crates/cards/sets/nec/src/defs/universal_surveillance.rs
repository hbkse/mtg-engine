use crate::ids::UNIVERSAL_SURVEILLANCE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Universal Surveillance: Improvise (Your artifacts can help cast this spell. Each artifact you tap after you're done activating mana abilities pays for {1}.)
// Draw X cards.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(
        UNIVERSAL_SURVEILLANCE,
        "Universal Surveillance",
        "{X}{U}{U}{U}",
    )
    .with_ability(Ability::improvise())
    .spell(
        vec![],
        Effect::DrawCards {
            player: PlayerRef::Controller,
            count: Amount::X,
        },
    )
}

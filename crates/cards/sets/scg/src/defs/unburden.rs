use crate::helpers::*;
use crate::ids::UNBURDEN;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Unburden: Target player discards two cards.
// Cycling {2} ({2}, Discard this card: Draw a card.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(UNBURDEN, "Unburden", "{1}{B}{B}")
        .spell(
            vec![TargetSpec::player()],
            discard_for(2, PlayerRef::Target(0)),
        )
        .with_ability(Ability::cycling("{2}"))
}

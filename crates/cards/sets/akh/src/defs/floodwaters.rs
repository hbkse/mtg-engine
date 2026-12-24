use crate::ids::FLOODWATERS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Floodwaters: Return up to two target creatures to their owners' hands.
// Cycling {2} ({2}, Discard this card: Draw a card.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(FLOODWATERS, "Floodwaters", "{4}{U}{U}")
        .spell(
            vec![TargetSpec::creature().up_to(Amount::Fixed(2))],
            Effect::ReturnToHand(Objects::EachTarget),
        )
        .with_ability(Ability::cycling("{2}"))
}

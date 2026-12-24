use crate::helpers::*;
use crate::ids::EVERDREAM;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Everdream: Draw a card.
// Splice onto instant or sorcery {2}{U} (As you cast an instant or sorcery spell, you may reveal this card from your hand and pay its splice cost. If you do, add this card's effects to that spell.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(EVERDREAM, "Everdream", "{1}{U}")
        .spell(vec![], Effect::draw(1))
        .with_ability(Ability::splice_onto(
            instant_or_sorcery_spell(),
            vec![mana("{2}{U}")],
        ))
}

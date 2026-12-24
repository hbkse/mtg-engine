use crate::ids::BEHOLD_THE_MULTIVERSE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Behold the Multiverse: Scry 2, then draw two cards.
// Foretell {1}{U} (During your turn, you may pay {2} and exile this card from your hand face down. Cast it on a later turn for its foretell cost.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(BEHOLD_THE_MULTIVERSE, "Behold the Multiverse", "{3}{U}")
        .spell(vec![], Effect::seq(vec![Effect::scry(2), Effect::draw(2)]))
        .with_ability(Ability::foretell("{1}{U}"))
}

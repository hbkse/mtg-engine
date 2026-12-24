use crate::ids::SOZINS_COMET;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Sozin's Comet: Each creature you control gains firebending 5 until end of turn. (Whenever it attacks, add {R}{R}{R}{R}{R}. This mana lasts until end of combat.)
// Foretell {2}{R} (During your turn, you may pay {2} and exile this card from your hand face down. Cast it on a later turn for its foretell cost.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SOZINS_COMET, "Sozin's Comet", "{3}{R}{R}")
        .spell(
            vec![],
            Effect::gain_ability(
                Objects::Matching(ObjectFilter::creature().you_control()),
                Ability::firebending(5),
            ),
        )
        .with_ability(Ability::foretell("{2}{R}"))
}

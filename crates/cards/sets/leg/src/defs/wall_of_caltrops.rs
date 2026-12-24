use crate::helpers::*;
use crate::ids::WALL_OF_CALTROPS;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, Predicate};

// Wall of Caltrops: Defender (This creature can't attack.)
// Whenever this creature blocks a creature, if at least one other Wall creature is blocking that creature and no non-Wall creatures are blocking that creature, this creature gains banding until end of turn. (If any creatures with banding you control are blocking a creature, you divide that creature's combat damage, not its controller, among any of the creatures it's being blocked by.)
pub fn card() -> CardDefinition {
    let blocking = || {
        ObjectFilter::creature()
            .blocking(ObjectFilter::creature().with(Predicate::Is(Objects::Triggering)))
    };
    CardDefinition::creature(WALL_OF_CALTROPS, "Wall of Caltrops", "{1}{W}", &["Wall"], 2, 1).with_keywords(&[Keyword::Defender]).with_ability(
 // Rule 603.4: an intervening "if".
 Ability::triggered_if(Trigger::Blocks { what: ObjectFilter::attached_self(), each_creature: true, blocked: None },
  Condition::All(vec![
   one_exists(blocking().subtype("Wall").other()),
   Condition::Not(Box::new(one_exists(blocking().not_subtype("Wall")))),
  ]), vec![], Effect::gain_keyword(Objects::This, Keyword::Banding))
 .with_text("Whenever this creature blocks a creature, if at least one other Wall creature is blocking that creature and no non-Wall creatures are blocking that creature, this creature gains banding until end of turn."))
}

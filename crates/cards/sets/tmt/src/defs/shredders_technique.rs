use crate::helpers::*;
use crate::ids::SHREDDERS_TECHNIQUE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Shredder's Technique: Sneak {B} (You may cast this spell for {B} if you also return an unblocked attacker you control to hand during the declare blockers step.)
// Destroy target creature or enchantment. If an enchantment was destroyed this way, you lose 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SHREDDERS_TECHNIQUE, "Shredder's Technique", "{2}{B}")
        .with_ability(Ability::sneak("{B}"))
        .spell(
            vec![TargetSpec::object(
                ObjectFilter::permanent().any_type(&[Creature, Enchantment]),
            )],
            Effect::seq(vec![
                Effect::Destroy(Objects::Target(0)).named("destroyed"),
                // The destroyed card, as it last existed on the battlefield
                // if it's gone (608.2h).
                Effect::when(
                    Condition::Matches {
                        what: Objects::named("destroyed"),
                        filter: ObjectFilter::in_zone(FilterZone::Any).with_type(Enchantment),
                    },
                    lose(2, PlayerRef::Controller),
                ),
            ]),
        )
}

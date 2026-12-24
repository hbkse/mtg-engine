use crate::ids::FROSTWEB_SPIDER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::ObjectFilter;

// Frostweb Spider: Reach (This creature can block creatures with flying.)
// Whenever this creature blocks a creature with flying, put a +1/+1 counter on this creature at end of combat.
pub fn card() -> CardDefinition {
    CardDefinition::creature(FROSTWEB_SPIDER, "Frostweb Spider", "{2}{G}", &["Spider"], 1, 3)
        .with_supertype(Supertype::Snow)
        .with_keywords(&[Keyword::Reach])
        .with_ability(
            Ability::triggered(
                Trigger::Blocks {
                    what: ObjectFilter::attached_self(),
                    each_creature: true,
                    blocked: Some(ObjectFilter::creature().with_keyword(Keyword::Flying)),
                },
                vec![],
                Effect::delayed(DelayedAt::EndOfCombat, Effect::plus_one_counters_on_self(1)),
            )
            .with_text("Whenever this creature blocks a creature with flying, put a +1/+1 counter on this creature at end of combat."),
        )
}

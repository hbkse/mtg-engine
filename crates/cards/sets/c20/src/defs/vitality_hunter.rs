use crate::helpers::*;
use crate::ids::VITALITY_HUNTER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Vitality Hunter: Lifelink
// {X}{W}{W}: Monstrosity X. (If this creature isn't monstrous, put X +1/+1 counters on it and it becomes monstrous.)
// When this creature becomes monstrous, put a lifelink counter on each of up to X target creatures.
pub fn card() -> CardDefinition {
    CardDefinition::creature(VITALITY_HUNTER, "Vitality Hunter", "{3}{W}", &["Nightmare"], 3, 4)
        .with_keywords(&[Keyword::Lifelink])
        .with_ability(Ability::monstrosity_x("{X}{W}{W}"))
        .with_ability(
            Ability::triggered(
                Trigger::becomes_monstrous(ObjectFilter::attached_self()),
                // Rule 701.37c: X is the monstrosity's X.
                vec![TargetSpec::creature().up_to(Amount::EventAmount)],
                // Rule 122.1b: keyword counters.
                put_counters(Objects::EachTarget, named("lifelink"), 1),
            )
            .with_text("When this creature becomes monstrous, put a lifelink counter on each of up to X target creatures."),
        )
}

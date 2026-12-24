use crate::ids::DARWIN_ADAPTIVE_MUTANT;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::object::CounterKind;

// Darwin, Adaptive Mutant: Evolve (Whenever a creature you control enters, if that creature has greater power or toughness than this creature, put a +1/+1 counter on this creature.)
// Remove two +1/+1 counters from Darwin: He gains indestructible until end of turn. (Damage and effects that say "destroy" don't destroy him.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DARWIN_ADAPTIVE_MUTANT,
        "Darwin, Adaptive Mutant",
        "{1}{G}",
        &["Mutant", "Hero"],
        2,
        1,
    )
    .legendary()
    .with_ability(Ability::evolve())
    .with_ability(
        Ability::activated(
            vec![Cost::RemoveCounters {
                counter: CounterKind::PlusOnePlusOne,
                count: 2,
            }],
            vec![],
            Effect::gain_keyword(Objects::This, Keyword::Indestructible),
        )
        .with_text(
            "Remove two +1/+1 counters from Darwin: He gains indestructible until end of turn.",
        ),
    )
}

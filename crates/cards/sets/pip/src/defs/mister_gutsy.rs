use crate::helpers::*;
use crate::ids::MISTER_GUTSY;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Mister Gutsy: Whenever you cast an Aura or Equipment spell, put a +1/+1 counter on this creature.
// When this creature dies, create X Junk tokens, where X is the number of +1/+1 counters on it. (They're artifacts with "{T}, Sacrifice this token: Exile the top card of your library. You may play that card this turn. Activate only as a sorcery.")
pub fn card() -> CardDefinition {
    CardDefinition::creature(MISTER_GUTSY, "Mister Gutsy", "{2}", &["Robot", "Soldier"], 1, 1)
.also_type(CardType::Artifact)
.with_ability(
    Ability::triggered(
        Trigger::casts(Who::You, ObjectFilter::spell().subtype("Aura").subtype("Equipment")),
        vec![],
        Effect::plus_one_counters_on_self(1),
    )
    .with_text("Whenever you cast an Aura or Equipment spell, put a +1/+1 counter on this creature."),
)
.with_ability(
    // Rule 608.2h: the counters it had as it died.
    Ability::when_dies(Effect::create_tokens_for(
        PlayerRef::Controller,
        token("pip", token_ids::JUNK),
        Amount::Quantity { of: Objects::This, what: Quantity::Counters(CounterKind::PlusOnePlusOne) },
    ))
    .with_text("When this creature dies, create X Junk tokens, where X is the number of +1/+1 counters on it. (They're artifacts with \"{T}, Sacrifice this token: Exile the top card of your library. You may play that card this turn. Activate only as a sorcery.\")"),
)
}

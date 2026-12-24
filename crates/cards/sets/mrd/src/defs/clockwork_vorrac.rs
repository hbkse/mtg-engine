use crate::helpers::*;
use crate::ids::CLOCKWORK_VORRAC;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Clockwork Vorrac: Trample
// This creature enters with four +1/+1 counters on it.
// Whenever this creature attacks or blocks, remove a +1/+1 counter from it at end of combat.
// {T}: Put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(CLOCKWORK_VORRAC, "Clockwork Vorrac", "{5}", &["Boar", "Beast"], 0, 0)
.also_type(CardType::Artifact)
.with_keywords(&[Keyword::Trample])
.with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::PlusOnePlusOne,
        count: Amount::Fixed(4),
        condition: None,
    }))
.with_ability(winds_down().with_text("Whenever this creature attacks or blocks, remove a +1/+1 counter from it at end of combat."))
.with_ability(
        Ability::activated(vec![Cost::Tap], vec![], plus_one_counter_on(Objects::This))
            .with_text("{T}: Put a +1/+1 counter on this creature."),
    )
}

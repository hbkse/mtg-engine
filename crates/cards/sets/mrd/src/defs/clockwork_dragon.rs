use crate::helpers::*;
use crate::ids::CLOCKWORK_DRAGON;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Clockwork Dragon: Flying
// This creature enters with six +1/+1 counters on it.
// Whenever this creature attacks or blocks, remove a +1/+1 counter from it at end of combat.
// {3}: Put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(CLOCKWORK_DRAGON, "Clockwork Dragon", "{7}", &["Dragon"], 0, 0)
.also_type(CardType::Artifact)
.with_keywords(&[Keyword::Flying])
.with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::PlusOnePlusOne,
        count: Amount::Fixed(6),
        condition: None,
    }))
.with_ability(winds_down().with_text("Whenever this creature attacks or blocks, remove a +1/+1 counter from it at end of combat."))
.with_ability(
        Ability::activated(vec![mana("{3}")], vec![], plus_one(Objects::This, 1))
            .with_text("{3}: Put a +1/+1 counter on this creature."),
    )
}

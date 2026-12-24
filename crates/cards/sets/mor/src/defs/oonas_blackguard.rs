use crate::helpers::*;
use crate::ids::OONAS_BLACKGUARD;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;

// Oona's Blackguard: Flying
// Each other Rogue creature you control enters with an additional +1/+1 counter on it.
// Whenever a creature you control with a +1/+1 counter on it deals combat damage to a player, that player discards a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        OONAS_BLACKGUARD,
        "Oona's Blackguard",
        "{1}{B}",
        &["Faerie", "Rogue"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::creature().subtype("Rogue").you_control().other(),
        counter: CounterKind::PlusOnePlusOne,
        count: Amount::Fixed(1),
        condition: None,
    }))
    .with_ability(
        Ability::triggered(
            Trigger::deals_damage(
                creatures_you_control().with_counter(CounterKind::PlusOnePlusOne),
                Some(true),
                DamageRecipient::Player(Who::Any),
            ),
            vec![],
            discard_for(1, PlayerRef::Triggering),
        )
        .with_text("Whenever a creature you control with a +1/+1 counter on it deals combat damage to a player, that player discards a card."),
    )
}

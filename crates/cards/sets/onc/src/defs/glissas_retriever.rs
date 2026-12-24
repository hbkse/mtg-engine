use crate::helpers::*;
use crate::ids::GLISSAS_RETRIEVER;
use mtg_engine_core::ability::{Ability, Keyword, Restriction, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Glissa's Retriever: Haste, toxic 3 (Players dealt combat damage by this creature also get three poison counters.)
// This creature can't be blocked by creatures with power 2 or less.
// Corrupted — When this creature dies, exile it. When you do, return up to X target cards from your graveyard to your hand, where X is the number of opponents who have three or more poison counters.
pub fn card() -> CardDefinition {
    let corrupted_opponents = Amount::CountPlayers {
        players: PlayerRef::EachOpponent,
        condition: Box::new(Condition::AmountAtLeast {
            amount: Amount::poison_counters(PlayerRef::ThatPlayer),
            n: 3,
        }),
    };
    CardDefinition::creature(GLISSAS_RETRIEVER, "Glissa's Retriever", "{5}{G}", &["Phyrexian", "Beast"], 6, 6)
.with_keywords(&[Keyword::Haste])
.with_ability(Ability::toxic(3))
.with_ability(Ability::Static(StaticAbility::Restriction {
    filter: ObjectFilter::attached_self(),
    restriction: Restriction::CantBeBlockedBy(ObjectFilter::creature().max_power(2)),
}))
.with_ability(Ability::triggered(
    Trigger::this_dies(),
    vec![],
    Effect::seq(vec![
        Effect::exile(Objects::This).named("exiled"),
        Effect::when(
            Condition::AmountAtLeast { amount: Amount::named("exiled"), n: 1 },
            Effect::ReflexiveTrigger {
                targets: vec![TargetSpec::object(ObjectFilter::card_in_graveyard().you_own()).up_to(corrupted_opponents)],
                effect: Box::new(Effect::ReturnToHand(Objects::EachTarget)),
            },
        ),
    ]),
).with_text("Corrupted — When this creature dies, exile it. When you do, return up to X target cards from your graveyard to your hand, where X is the number of opponents who have three or more poison counters."))
}

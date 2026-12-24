use crate::helpers::*;
use crate::ids::ED_E_LONESOME_EYEBOT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::ObjectFilter;

// ED-E, Lonesome Eyebot: Flying
// ED-E My Love — Whenever you attack, if the number of attacking creatures is greater than the number of quest counters on ED-E, put a quest counter on it.
// {2}, Sacrifice ED-E: Draw a card, then draw an additional card for each quest counter on ED-E.
pub fn card() -> CardDefinition {
    let quest_counters = || Amount::Quantity {
        of: Objects::This,
        what: Quantity::Counters(named("quest")),
    };
    CardDefinition::creature(ED_E_LONESOME_EYEBOT, "ED-E, Lonesome Eyebot", "{3}", &["Robot"], 2, 1)
.legendary()
.also_type(CardType::Artifact)
.with_keywords(&[Keyword::Flying])
// Rule 603.4: an intervening "if", checked as it triggers and as it resolves.
.with_ability(
    Ability::triggered_if(
        Trigger::attack(Who::You, 1),
        Condition::AmountAtLeast {
            amount: Amount::Minus(
                Box::new(count(ObjectFilter::creature().attacking())),
                Box::new(quest_counters()),
            ),
            n: 1,
        },
        vec![],
        put_counters(Objects::This, named("quest"), 1),
    )
    .with_text("ED-E My Love — Whenever you attack, if the number of attacking creatures is greater than the number of quest counters on ED-E, put a quest counter on it."),
)
.with_ability(
    Ability::activated(
        vec![mana("{2}"), Cost::SacrificeThis],
        vec![],
        // Rule 608.2h: the counters it had as it was sacrificed.
        Effect::seq(vec![
            Effect::draw(1),
            Effect::DrawCards { player: PlayerRef::Controller, count: quest_counters() },
        ]),
    )
    .with_text("{2}, Sacrifice ED-E: Draw a card, then draw an additional card for each quest counter on ED-E."),
)
}

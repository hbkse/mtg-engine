use crate::ids::FANGORN_TREE_SHEPHERD;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, ManaProduce};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::ObjectFilter;

// Fangorn, Tree Shepherd: Treefolk you control have vigilance.
// Whenever one or more Treefolk you control attack, add twice that much {G}.
// You don't lose unspent green mana as steps and phases end.
pub fn card() -> CardDefinition {
    let your_treefolk = || ObjectFilter::permanent().subtype("Treefolk").you_control();
    CardDefinition::creature(
        FANGORN_TREE_SHEPHERD,
        "Fangorn, Tree Shepherd",
        "{4}{G}{G}{G}",
        &["Treefolk"],
        4,
        10,
    )
    .legendary()
    .with_ability(Ability::grant(your_treefolk(), Keyword::Vigilance))
    .with_ability(
        Ability::triggered(
            Trigger::OneOrMore(EventFilter::new(EventKind::Attacked).object(your_treefolk())),
            vec![],
            Effect::produce(ManaProduce::ChoiceCounted {
                options: vec![ManaType::Green],
                count: Amount::Scaled(Box::new(Amount::EventAmount), 2),
            }),
        )
        .with_text("Whenever one or more Treefolk you control attack, add twice that much {G}."),
    )
    // Rule 106.4.
    .with_ability(Ability::Static(StaticAbility::KeepUnspentMana {
        mana: Some(ManaType::Green),
        who: Who::You,
    }))
}

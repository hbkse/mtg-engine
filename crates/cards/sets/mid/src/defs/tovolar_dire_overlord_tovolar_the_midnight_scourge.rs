use crate::helpers::*;
use crate::ids::TOVOLAR_DIRE_OVERLORD_TOVOLAR_THE_MIDNIGHT_SCOURGE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::*;

// Tovolar, Dire Overlord: Whenever a Wolf or Werewolf you control deals combat damage to a player, draw a card.
// At the beginning of your upkeep, if you control three or more Wolves and/or Werewolves, it becomes night. Then transform any number of Human Werewolves you control.
// Daybound
// // Tovolar, the Midnight Scourge: Whenever a Wolf or Werewolf you control deals combat damage to a player, draw a card.
// {X}{R}{G}: Target Wolf or Werewolf you control gets +X/+0 and gains trample until end of turn.
// Nightbound
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TOVOLAR_DIRE_OVERLORD_TOVOLAR_THE_MIDNIGHT_SCOURGE,
        "Tovolar, Dire Overlord",
        "{1}{R}{G}",
        &["Human", "Werewolf"],
        3,
        3,
    )
    .legendary()
    .with_ability(Ability::triggered(
        Trigger::deals_damage(ObjectFilter::permanent().you_control().with(Predicate::Subtype(vec!["Wolf".into(), "Werewolf".into()])), Some(true), DamageRecipient::Player(Who::Any)),
        vec![],
        Effect::draw(1),
    )
    .with_text("Whenever a Wolf or Werewolf you control deals combat damage to a player, draw a card."))
    .with_ability(Ability::triggered_if(
        Trigger::your_upkeep(),
        Condition::AmountAtLeast {
            amount: count(ObjectFilter::permanent().you_control().with(Predicate::Subtype(vec!["Wolf".into(), "Werewolf".into()]))),
            n: 3,
        },
        vec![],
        Effect::seq(vec![
            Effect::becomes_night(),
            Effect::ChooseObjects {
                chooser: PlayerRef::Controller,
                filter: ObjectFilter::permanent().you_control()
                    .with(Predicate::Subtype(vec!["Human".into()]))
                    .with(Predicate::Subtype(vec!["Werewolf".into()])),
                count: Amount::Fixed(i32::MAX),
                add_to_chosen: false,
                per_type: false,
                up_to: true,
                together: vec![],
            }.named("chosen"),
            Effect::Transform(Objects::named("chosen")),
        ]),
    )
    .with_text("At the beginning of your upkeep, if you control three or more Wolves and/or Werewolves, it becomes night. Then transform any number of Human Werewolves you control."))
    .with_ability(Ability::daybound())
    .with_back_face(
        CardDefinition::creature(
            TOVOLAR_DIRE_OVERLORD_TOVOLAR_THE_MIDNIGHT_SCOURGE,
            "Tovolar, the Midnight Scourge",
            "",
            &["Werewolf"],
            4,
            4,
        )
        .legendary()
        .with_color_indicator(&[Color::Red, Color::Green])
        .with_ability(Ability::triggered(
        Trigger::deals_damage(ObjectFilter::permanent().you_control().with(Predicate::Subtype(vec!["Wolf".into(), "Werewolf".into()])), Some(true), DamageRecipient::Player(Who::Any)),
        vec![],
        Effect::draw(1),
    )
    .with_text("Whenever a Wolf or Werewolf you control deals combat damage to a player, draw a card."))
        .with_ability(Ability::activated(vec![mana("{X}{R}{G}")], vec![TargetSpec::object(ObjectFilter::permanent().you_control().with(Predicate::Subtype(vec!["Wolf".into(), "Werewolf".into()])))], Effect::seq(vec![Effect::Pump { what: Objects::Target(0), power: Amount::X, toughness: Amount::Fixed(0) }, Effect::gain_keyword(Objects::Target(0), Keyword::Trample)])).with_text("{X}{R}{G}: Target Wolf or Werewolf you control gets +X/+0 and gains trample until end of turn."))
        .with_ability(Ability::nightbound()),
    )
}

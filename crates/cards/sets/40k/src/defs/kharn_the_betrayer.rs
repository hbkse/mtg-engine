use crate::ids::KHARN_THE_BETRAYER;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::ObjectFilter;

// Khârn the Betrayer: Berzerker — Khârn the Betrayer attacks or blocks each combat if able.
// Sigil of Corruption — When you lose control of Khârn the Betrayer, draw two cards.
// The Betrayer — If damage would be dealt to Khârn the Betrayer, prevent that damage and an opponent of your choice gains control of it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KHARN_THE_BETRAYER,
        "Khârn the Betrayer",
        "{3}{R}",
        &["Astartes", "Berserker"],
        5,
        1,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::AttacksEachCombatIfAble,
    }))
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::BlocksIfAble,
    }))
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![
                Trigger::this_leaves(),
                Trigger::On(
                    EventFilter::gains_control(Who::Opponent, Who::You)
                        .object(ObjectFilter::attached_self()),
                ),
            ]),
            vec![],
            Effect::draw(2),
        )
        .with_text(
            "Sigil of Corruption — When you lose control of Khârn the Betrayer, draw two cards.",
        ),
    )
    .with_ability(Ability::Static(StaticAbility::Prevent {
        combat: None,
        to: Some(ObjectFilter::attached_self()),
        from: None,
        to_player: None,
        amount: Default::default(),
        // Rule 615.5: the change of control happens at once, as part of this
        // effect; "an opponent of your choice" is the only one (102.2).
        then: Some(Box::new(Effect::GainControl {
            what: Objects::This,
            player: PlayerRef::EachOpponent,
            until_end_of_turn: false,
        })),
    }))
}

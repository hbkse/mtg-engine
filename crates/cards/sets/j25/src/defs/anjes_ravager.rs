use crate::ids::ANJES_RAVAGER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Anje's Ravager: This creature attacks each combat if able.
// Whenever this creature attacks, discard your hand, then draw three cards.
// Madness {1}{R} (If you discard this card, discard it into exile. When you do, cast it for its madness cost or put it into your graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ANJES_RAVAGER,
        "Anje's Ravager",
        "{2}{R}",
        &["Vampire", "Berserker"],
        3,
        3,
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::AttacksEachCombatIfAble,
    }))
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            Effect::seq(vec![
                Effect::Discard {
                    player: PlayerRef::Controller,
                    count: None,
                },
                Effect::draw(3),
            ]),
        )
        .with_text("Whenever this creature attacks, discard your hand, then draw three cards."),
    )
    .with_ability(Ability::madness("{1}{R}"))
}

use crate::helpers::*;
use crate::ids::ASSAULT_SUIT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;
use mtg_engine_core::turn::Step;

// Assault Suit: Equipped creature gets +2/+2, has haste, can't attack you or planeswalkers you control, and can't be sacrificed.
// At the beginning of each opponent's upkeep, you may have that player gain control of equipped creature until end of turn. If you do, untap it.
// Equip {3}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(ASSAULT_SUIT, "Assault Suit", "{4}", "{3}")
    .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 2))
    .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Haste))
    // Rule 109.5: "you" is this Equipment's controller.
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached(),
        restriction: Restriction::cant_attack_player_or_planeswalkers(Who::You),
    }))
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached(),
        restriction: Restriction::CantBeSacrificed,
    }))
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::Upkeep, Who::Opponent),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::seq(vec![
                    Effect::GainControl {
                        what: Objects::Attached,
                        player: PlayerRef::Triggering,
                        until_end_of_turn: true,
                    },
                    Effect::Untap(Objects::Attached),
                ])),
            },
        )
        .with_text("At the beginning of each opponent's upkeep, you may have that player gain control of equipped creature until end of turn. If you do, untap it."),
    )
}

use crate::helpers::*;
use crate::ids::VINDICTIVE_LICH;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;
use mtg_engine_core::mana::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;
use mtg_engine_core::turn::Step;

// Vindictive Lich: When this creature dies, choose one or more. Each mode must target a different player.
// • Target opponent sacrifices a creature of their choice.
// • Target opponent discards two cards.
// • Target opponent loses 5 life.
pub fn card() -> CardDefinition {
    // Rule 115.3, as the text says: each mode's opponent is a different one
    // (so with one opponent, one mode).
    let target_opponent = || vec![TargetSpec::opponent().each_different()];
    CardDefinition::creature(
        VINDICTIVE_LICH,
        "Vindictive Lich",
        "{3}{B}",
        &["Zombie", "Wizard"],
        4,
        1,
    )
    .with_ability(
        Ability::triggered_modal_choose(
            Trigger::dies(ObjectFilter::attached_self()),
            None,
            3,
            vec![
                (
                    target_opponent(),
                    Effect::PlayerSacrifices {
                        player: PlayerRef::Target(0),
                        filter: ObjectFilter::creature(),
                        count: Amount::Fixed(1),
                    },
                ),
                (target_opponent(), discard_for(2, PlayerRef::Target(0))),
                (target_opponent(), lose(5, PlayerRef::Target(0))),
            ],
        )
        .choosing_at_least(1)
        .with_text("When this creature dies, choose one or more. Each mode must target a different player.\n• Target opponent sacrifices a creature of their choice.\n• Target opponent discards two cards.\n• Target opponent loses 5 life."),
    )
}

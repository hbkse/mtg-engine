use crate::helpers::*;
use crate::ids::OB_NIXILIS_UNSHACKLED;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Ob Nixilis, Unshackled: Flying, trample
// Whenever an opponent searches their library, that player sacrifices a creature of their choice and loses 10 life.
// Whenever another creature dies, put a +1/+1 counter on Ob Nixilis.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        OB_NIXILIS_UNSHACKLED,
        "Ob Nixilis, Unshackled",
        "{4}{B}{B}",
        &["Demon"],
        4,
        4,
    )
    .legendary()
    .with_keywords(&[Flying, Trample])
    .with_ability(
        // Rule 701.23a.
        Ability::triggered(
            Trigger::searches_library(Who::Opponent, true),
            vec![],
            Effect::seq(vec![
                Effect::PlayerSacrifices {
                    player: PlayerRef::Triggering,
                    filter: ObjectFilter::creature(),
                    count: Amount::Fixed(1),
                },
                lose(10, PlayerRef::Triggering),
            ]),
        )
        .with_text("Whenever an opponent searches their library, that player sacrifices a creature of their choice and loses 10 life."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::dies(ObjectFilter::creature().other()),
            vec![],
            plus_one_counter(Objects::This),
        )
        .with_text("Whenever another creature dies, put a +1/+1 counter on Ob Nixilis."),
    )
}

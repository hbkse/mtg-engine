use crate::helpers::*;
use crate::ids::ELENA_TURK_RECRUIT;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Elena, Turk Recruit: When Elena enters, return target non-Assassin historic card from your graveyard to your hand. (Artifacts, legendaries, and Sagas are historic.)
// Whenever you cast a historic spell, put a +1/+1 counter on Elena.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ELENA_TURK_RECRUIT,
        "Elena, Turk Recruit",
        "{2}{W}",
        &["Human", "Assassin"],
        1,
        4,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .you_own()
                    .not_subtype("Assassin")
                    .historic(),
            )],
            Effect::ReturnToHand(Objects::Target(0)),
        )
        .with_text("When Elena enters, return target non-Assassin historic card from your graveyard to your hand."),
    )
    .with_ability(
        Ability::triggered(
            historic_spell_cast(),
            vec![],
            Effect::plus_one_counters_on_self(1),
        )
        .with_text("Whenever you cast a historic spell, put a +1/+1 counter on Elena."),
    )
}

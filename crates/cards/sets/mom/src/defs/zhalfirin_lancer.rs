use crate::ids::ZHALFIRIN_LANCER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Zhalfirin Lancer: Whenever another Knight you control enters, this creature gets +1/+1 and gains vigilance until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ZHALFIRIN_LANCER,
        "Zhalfirin Lancer",
        "{2}{W}",
        &["Human", "Knight"],
        3,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::enters(
                ObjectFilter::permanent()
                    .subtype("Knight")
                    .you_control()
                    .other(),
            ),
            vec![],
            Effect::seq(vec![
                Effect::pump_self(1, 1),
                Effect::gain_keyword(Objects::This, Keyword::Vigilance),
            ]),
        )
        .with_text("Whenever another Knight you control enters, this creature gets +1/+1 and gains vigilance until end of turn."),
    )
}

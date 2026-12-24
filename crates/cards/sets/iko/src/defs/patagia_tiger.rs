use crate::ids::PATAGIA_TIGER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Patagia Tiger: Flying
// When this creature enters, target Human you control gets +2/+2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(PATAGIA_TIGER, "Patagia Tiger", "{4}{W}", &["Cat"], 3, 4)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::object(
                    ObjectFilter::permanent().you_control().subtype("Human"),
                )],
                Effect::pump(0, 2, 2),
            )
            .with_text(
                "When this creature enters, target Human you control gets +2/+2 until end of turn.",
            ),
        )
}

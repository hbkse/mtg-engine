use crate::helpers::*;
use crate::ids::LITA_MECHANICAL_ENGINEER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;
use mtg_engine_core::mana::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::state::*;
use mtg_engine_core::target::*;
use mtg_engine_core::turn::Step;

// Lita, Mechanical Engineer: Vigilance
// At the beginning of your end step, untap each other artifact creature you control.
// {3}{W}, {T}: Create a 5/5 colorless Vehicle artifact token named Zeppelin with flying and crew 3. (It has "Tap any number of creatures you control with total power 3 or more: This token becomes an artifact creature until end of turn.")
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LITA_MECHANICAL_ENGINEER,
        "Lita, Mechanical Engineer",
        "{2}{W}",
        &["Artificer"],
        3,
        3,
    )
    .legendary()
    .also_type(CardType::Artifact)
    .with_keywords(&[Keyword::Vigilance])
    .with_ability(
        Ability::triggered(
            Trigger::your_end_step(),
            vec![],
            Effect::Untap(Objects::Matching(
                creatures_you_control()
                    .with(Predicate::Type(vec![CardType::Artifact]))
                    .other(),
            )),
        )
        .with_text("At the beginning of your end step, untap each other artifact creature you control."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{3}{W}"), Cost::Tap],
            vec![],
            Effect::create_tokens(
                CardDefinition::artifact_token("Zeppelin", &["Vehicle"])
                    .with_pt(5, 5)
                    .with_keywords(&[Keyword::Flying])
                    .with_ability(Ability::crew(3)),
                1,
            ),
        )
        .with_text("{3}{W}, {T}: Create a 5/5 colorless Vehicle artifact token named Zeppelin with flying and crew 3."),
    )
}

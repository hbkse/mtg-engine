use crate::helpers::*;
use crate::ids::KYODAI_SOUL_OF_KAMIGAWA;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ForAsLongAs, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Kyodai, Soul of Kamigawa: Flash
// Flying
// When Kyodai enters, another target permanent gains indestructible for as long as you control Kyodai.
// {W}{U}{B}{R}{G}: Kyodai gets +5/+5 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KYODAI_SOUL_OF_KAMIGAWA,
        "Kyodai, Soul of Kamigawa",
        "{3}{W}",
        &["Dragon", "Spirit"],
        3,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::Flash, Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(ObjectFilter::permanent().other())],
            // Rule 611.2b: for as long as you control Kyodai.
            Effect::ForAsLongAs {
                condition: ForAsLongAs::YouControlSource,
                effect: Box::new(Effect::gain_keyword(
                    Objects::Target(0),
                    Keyword::Indestructible,
                )),
            },
        )
        .with_text("When Kyodai enters, another target permanent gains indestructible for as long as you control Kyodai."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{W}{U}{B}{R}{G}")],
            vec![],
            Effect::pump_self(5, 5),
        )
        .with_text("{W}{U}{B}{R}{G}: Kyodai gets +5/+5 until end of turn."),
    )
}

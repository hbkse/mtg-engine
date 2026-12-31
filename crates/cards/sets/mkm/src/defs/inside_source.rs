use crate::helpers::{create_detective, mana};
use crate::ids::INSIDE_SOURCE;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Inside Source: When this creature enters, create a 2/2 white and blue Detective creature token.
// {3}, {T}: Target Detective you control gets +2/+0 and gains vigilance until end of turn. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::creature(INSIDE_SOURCE, "Inside Source", "{2}{W}", &["Human", "Citizen"], 1, 1)
        .with_ability(
            Ability::when_enters(create_detective(1))
                .with_text("When this creature enters, create a 2/2 white and blue Detective creature token."),
        )
        .with_ability(
            Ability::activated_sorcery(
                vec![mana("{3}"), Cost::Tap],
                vec![TargetSpec::object(ObjectFilter::permanent().subtype("Detective").you_control())],
                Effect::seq(vec![
                    Effect::pump(0, 2, 0),
                    Effect::gain_keyword(Objects::Target(0), Keyword::Vigilance),
                ]),
            )
            .with_text("{3}, {T}: Target Detective you control gets +2/+0 and gains vigilance until end of turn. Activate only as a sorcery."),
        )
}

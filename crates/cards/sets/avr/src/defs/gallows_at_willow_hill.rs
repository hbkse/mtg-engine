use crate::helpers::*;
use crate::ids::GALLOWS_AT_WILLOW_HILL;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Gallows at Willow Hill: {3}, {T}, Tap three untapped Humans you control: Destroy target creature. Its controller creates a 1/1 white Spirit creature token with flying.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(GALLOWS_AT_WILLOW_HILL, "Gallows at Willow Hill", "{3}").with_ability(
        Ability::activated(
            vec![
                mana("{3}"),
                Cost::Tap,
                Cost::tap_matching(ObjectFilter::permanent().you_control().subtype("Human"), 3),
            ],
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                Effect::Destroy(Objects::Target(0)),
                Effect::create_tokens_for(
                    PlayerRef::ControllerOfTarget(0),
                    token("avr", token_ids::SPIRIT_1_1_WHITE_FLYING),
                    Amount::Fixed(1),
                ),
            ]),
        )
        .with_text("{3}, {T}, Tap three untapped Humans you control: Destroy target creature. Its controller creates a 1/1 white Spirit creature token with flying."),
    )
}

use crate::helpers::*;
use crate::ids::THE_SHIRE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::*;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::ObjectFilter;

// The Shire: The Shire enters tapped unless you control a legendary creature.
// {T}: Add {G}.
// {1}{G}, {T}, Tap an untapped creature you control: Create a Food token.
pub fn card() -> CardDefinition {
    CardDefinition::land(THE_SHIRE, "The Shire")
        .legendary()
        .with_ability(enters_tapped_unless(you_control_one(
            ObjectFilter::creature()
                .supertype(Supertype::Legendary)
                .you_control(),
        )))
        .with_ability(Ability::tap_for_mana(ManaType::Green))
        .with_ability(
            Ability::activated(
                vec![
                    mana("{1}{G}"),
                    Cost::Tap,
                    Cost::tap_matching(creatures_you_control().tapped(false), 1),
                ],
                vec![],
                Effect::create_tokens(token("ltr", token_ids::FOOD), 1),
            )
            .with_text("{1}{G}, {T}, Tap an untapped creature you control: Create a Food token."),
        )
}

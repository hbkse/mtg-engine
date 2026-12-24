use crate::helpers::*;
use crate::ids::AJANI_ADVERSARY_OF_TYRANTS;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Ajani, Adversary of Tyrants: +1: Put a +1/+1 counter on each of up to two target creatures.
// −2: Return target creature card with mana value 2 or less from your graveyard to the battlefield.
// −7: You get an emblem with "At the beginning of your end step, create three 1/1 white Cat creature tokens with lifelink."
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(
        AJANI_ADVERSARY_OF_TYRANTS,
        "Ajani, Adversary of Tyrants",
        "{2}{W}{W}",
        "Ajani",
        4,
    )
    .legendary()
    .with_ability(
        Ability::loyalty(
            1,
            vec![TargetSpec::creature().up_to(Amount::Fixed(2))],
            plus_one_counter_on(Objects::EachTarget),
        )
        .with_text("+1: Put a +1/+1 counter on each of up to two target creatures."),
    )
    .with_ability(
        Ability::loyalty(
            -2,
            vec![TargetSpec::object(
                creature_card_in_your_graveyard().max_mana_value(2),
            )],
            Effect::PutOntoBattlefield {
                what: Objects::Target(0),
                owner_controls: false,
                under: None,
                attached_to: None,
                tapped: false,
                counters: vec![],
            },
        )
        .with_text("−2: Return target creature card with mana value 2 or less from your graveyard to the battlefield."),
    )
    .with_ability(
        Ability::loyalty(
            -7,
            vec![],
            Effect::CreateEmblem {
                player: mtg_engine_core::effect::PlayerRef::Controller,
                abilities: vec![Ability::triggered(
                    Trigger::your_end_step(),
                    vec![],
                    Effect::create_tokens(token("m19", token_ids::CAT_1_1_WHITE_LIFELINK), 3),
                )
                .with_text("At the beginning of your end step, create three 1/1 white Cat creature tokens with lifelink.")],
            },
        )
        .with_text("−7: You get an emblem with \"At the beginning of your end step, create three 1/1 white Cat creature tokens with lifelink.\""),
    )
}

use crate::helpers::*;
use crate::ids::{THE_MIGHTSTONE_AND_WEAKSTONE, URZA_LORD_PROTECTOR, URZA_PLANESWALKER};
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Urza, Lord Protector: Artifact, instant, and sorcery spells you cast cost {1} less to cast.
// {7}: If you both own and control Urza, Lord Protector and an artifact named The Mightstone and Weakstone, exile them, then meld them into Urza, Planeswalker. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    let stones = || {
        ObjectFilter::permanent()
            .with_type(CardType::Artifact)
            .named("The Mightstone and Weakstone")
    };
    CardDefinition::creature(
        URZA_LORD_PROTECTOR,
        "Urza, Lord Protector",
        "{1}{W}{U}",
        &["Human", "Artificer"],
        2,
        4,
    )
    .legendary()
    .melds_with(THE_MIGHTSTONE_AND_WEAKSTONE, URZA_PLANESWALKER)
    // Rule 118.7a.
    .with_ability(Ability::Static(StaticAbility::CostReduction {
        spells: ObjectFilter::spell().any_type(&[
            CardType::Artifact,
            CardType::Instant,
            CardType::Sorcery,
        ]),
        amount: 1,
        per: None,
    }))
    .with_ability(
        // Rules 701.42a / 713.1a.
        Ability::activated_sorcery(
            vec![mana("{7}")],
            vec![],
            Effect::when(
                you_own_and_control_this_and(stones()),
                Effect::meld_with(stones().you_own().you_control()),
            ),
        )
        .with_text("{7}: If you both own and control Urza, Lord Protector and an artifact named The Mightstone and Weakstone, exile them, then meld them into Urza, Planeswalker. Activate only as a sorcery."),
    )
}

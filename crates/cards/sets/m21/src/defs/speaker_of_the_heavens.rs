use crate::helpers::*;
use crate::ids::SPEAKER_OF_THE_HEAVENS;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, PlayerRef};

// Speaker of the Heavens: Vigilance, lifelink (Attacking doesn't cause this creature to tap. Damage dealt by this creature also causes you to gain that much life.)
// {T}: Create a 4/4 white Angel creature token with flying. Activate only if you have at least 7 life more than your starting life total and only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SPEAKER_OF_THE_HEAVENS,
        "Speaker of the Heavens",
        "{W}",
        &["Human", "Cleric"],
        1,
        1,
    )
    .with_keywords(&[Vigilance, Lifelink])
    .with_ability(
        Ability::Activated(ActivatedAbility {
            sorcery_speed: true,
            // Rules 602.5b / 103.4: at least 7 life more than the starting
            // life total.
            condition: Some(Condition::AmountAtLeast {
                amount: Amount::Minus(
                    Box::new(Amount::LifeOf(PlayerRef::Controller)),
                    Box::new(Amount::StartingLife),
                ),
                n: 7,
            }),
            ..ActivatedAbility::new(
                vec![Cost::Tap],
                vec![],
                Effect::create_tokens(token("m21", token_ids::ANGEL_4_4_WHITE_FLYING), 1),
            )
        })
        .with_text("{T}: Create a 4/4 white Angel creature token with flying. Activate only if you have at least 7 life more than your starting life total and only as a sorcery."),
    )
}

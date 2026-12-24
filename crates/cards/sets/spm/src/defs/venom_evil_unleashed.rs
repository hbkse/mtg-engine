use crate::helpers::*;
use crate::ids::VENOM_EVIL_UNLEASHED;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Venom, Evil Unleashed: Deathtouch
// {2}{B}, Exile this card from your graveyard: Put two +1/+1 counters on target creature. It gains deathtouch until end of turn. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VENOM_EVIL_UNLEASHED,
        "Venom, Evil Unleashed",
        "{4}{B}",
        &["Symbiote", "Villain"],
        4,
        5,
    )
    .legendary()
    .with_keywords(&[Keyword::Deathtouch])
    .with_ability(
        Ability::Activated(ActivatedAbility {
            from_graveyard: true,
            sorcery_speed: true,
            ..ActivatedAbility::new(
                vec![mana("{2}{B}"), Cost::ExileThis],
                vec![TargetSpec::creature()],
                Effect::seq(vec![
                    plus_one(Objects::Target(0), 2),
                    Effect::gain_keyword(Objects::Target(0), Keyword::Deathtouch),
                ]),
            )
        })
        .with_text("{2}{B}, Exile this card from your graveyard: Put two +1/+1 counters on target creature. It gains deathtouch until end of turn. Activate only as a sorcery."),
    )
}

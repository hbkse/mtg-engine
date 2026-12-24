use crate::ids::HURL_THROUGH_HELL;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Hurl Through Hell: Exile target creature. Until the end of your next turn, you may cast that card and you may spend mana as though it were mana of any color to cast that spell.
pub fn card() -> CardDefinition {
    CardDefinition::instant(HURL_THROUGH_HELL, "Hurl Through Hell", "{2}{B}{R}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::exile(Objects::Target(0)).named("exiled"),
            // Rules 601.3 / 609.4b.
            Effect::MayPlay {
                what: Objects::named("exiled"),
                choose: None,
                until: PlayUntil::EndOfYourNextTurn,
                free: false,
                cast_only: true,
                terms: PlayTerms {
                    any_color: true,
                    ..Default::default()
                },
            },
        ]),
    )
}

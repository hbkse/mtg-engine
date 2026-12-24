use crate::ids::OUTRAGEOUS_ROBBERY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayTerms, PlayUntil, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Outrageous Robbery: Target opponent exiles the top X cards of their library face down. You may look at and play those cards for as long as they remain exiled. If you cast a spell this way, you may spend mana as though it were mana of any type to cast it.
pub fn card() -> CardDefinition {
    CardDefinition::instant(OUTRAGEOUS_ROBBERY, "Outrageous Robbery", "{X}{B}{B}").spell(
        vec![TargetSpec::opponent()],
        Effect::seq(vec![
            Effect::ExileFaceDown(Objects::TopOfLibrary {
                of: PlayerRef::Target(0),
                count: Box::new(Amount::X),
            })
            .named("exiled"),
            Effect::MayPlay {
                what: Objects::named("exiled"),
                choose: None,
                until: PlayUntil::WhileExiled,
                free: false,
                cast_only: false,
                terms: PlayTerms {
                    any_mana: true,
                    ..Default::default()
                },
            },
        ]),
    )
}

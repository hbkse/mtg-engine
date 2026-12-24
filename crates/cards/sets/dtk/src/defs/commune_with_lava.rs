use crate::ids::COMMUNE_WITH_LAVA;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Commune with Lava: Exile the top X cards of your library. Until the end of your next turn, you may play those cards.
pub fn card() -> CardDefinition {
    CardDefinition::instant(COMMUNE_WITH_LAVA, "Commune with Lava", "{X}{R}{R}").spell(
        vec![],
        Effect::seq(vec![
            Effect::exile(Objects::TopOfLibrary {
                of: PlayerRef::Controller,
                count: Box::new(Amount::X),
            })
            .named("exiled"),
            Effect::MayPlay {
                what: Objects::named("exiled"),
                choose: None,
                until: PlayUntil::EndOfYourNextTurn,
                free: false,
                cast_only: false,
                terms: Default::default(),
            },
        ]),
    )
}

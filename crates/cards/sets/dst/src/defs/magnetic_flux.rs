use crate::helpers::*;
use crate::ids::MAGNETIC_FLUX;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::Predicate;

// Magnetic Flux: Artifact creatures you control gain flying until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(MAGNETIC_FLUX, "Magnetic Flux", "{2}{U}").spell(
        vec![],
        Effect::gain_keyword(
            Objects::Matching(
                creatures_you_control().with(Predicate::Type(vec![CardType::Artifact])),
            ),
            Keyword::Flying,
        ),
    )
}

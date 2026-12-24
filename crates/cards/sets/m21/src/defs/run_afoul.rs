use crate::ids::RUN_AFOUL;
use mtg_engine_core::ability::Keyword::Flying;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Run Afoul: Target opponent sacrifices a creature of their choice with flying.
pub fn card() -> CardDefinition {
    CardDefinition::instant(RUN_AFOUL, "Run Afoul", "{G}").spell(
        vec![TargetSpec::opponent()],
        Effect::PlayerSacrifices {
            player: PlayerRef::Target(0),
            filter: ObjectFilter::creature().with_keyword(Flying),
            count: Amount::Fixed(1),
        },
    )
}

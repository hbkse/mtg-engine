use crate::ids::FOWL_STRIKE;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Fowl Strike: Destroy target creature with flying.
// Reinforce 2—{2}{G} ({2}{G}, Discard this card: Put two +1/+1 counters on target creature.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(FOWL_STRIKE, "Fowl Strike", "{1}{G}")
        .spell(
            vec![TargetSpec::object(
                ObjectFilter::creature().with_keyword(Keyword::Flying),
            )],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_ability(Ability::reinforce(Amount::Fixed(2), "{2}{G}"))
}

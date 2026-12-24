use crate::ids::RATHI_DRAGON;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// Rathi Dragon: Flying (This creature can't be blocked except by creatures with flying or reach.)
// When this creature enters, sacrifice it unless you sacrifice two Mountains.
pub fn card() -> CardDefinition {
    CardDefinition::creature(RATHI_DRAGON, "Rathi Dragon", "{2}{R}{R}", &["Dragon"], 5, 5)
        .with_keywords(&[Flying])
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![],
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::SacrificeSeveral {
                        filter: ObjectFilter::permanent().subtype("Mountain"),
                        count: 2,
                    },
                    then: None,
                    otherwise: Some(Box::new(Effect::sacrifice(Objects::This))),
                },
            )
            .with_text(
                "When this creature enters, sacrifice it unless you sacrifice two Mountains.",
            ),
        )
}

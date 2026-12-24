use crate::helpers::*;
use crate::ids::RISHADAN_BRIGAND;
use mtg_engine_core::ability::{Ability, Keyword, Restriction, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// Rishadan Brigand: Flying
// When this creature enters, each opponent sacrifices a permanent of their choice unless they pay {3}.
// This creature can block only creatures with flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(RISHADAN_BRIGAND, "Rishadan Brigand", "{4}{U}", &["Human", "Pirate"], 3, 2)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![],
                Effect::PayOrElse {
                    payer: PlayerRef::EachOpponent,
                    cost: ResolutionCost::Mana {
                        mana: cost("{3}"),
                        life: 0,
                    },
                    then: None,
                    otherwise: Some(Box::new(Effect::PlayerSacrifices {
                        player: PlayerRef::EachOpponent,
                        filter: ObjectFilter::permanent(),
                        count: Amount::Fixed(1),
                    })),
                },
            )
            .with_text("When this creature enters, each opponent sacrifices a permanent of their choice unless they pay {3}."),
        )
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::can_block_only(
                ObjectFilter::creature().with_keyword(Keyword::Flying),
            ),
        }))
}

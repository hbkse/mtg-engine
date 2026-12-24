use crate::helpers::*;
use crate::ids::CRAWL_FROM_THE_CELLAR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;

// Crawl from the Cellar: Return target creature card from your graveyard to your hand. Put a +1/+1 counter on up to one target Zombie you control.
// Flashback {3}{B} (You may cast this card from your graveyard for its flashback cost. Then exile it.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(CRAWL_FROM_THE_CELLAR, "Crawl from the Cellar", "{B}")
        .with_ability(Ability::flashback("{3}{B}"))
        .spell(
            vec![
                TargetSpec::object(creature_card_in_your_graveyard()),
                TargetSpec::object(ObjectFilter::permanent().you_control().subtype("Zombie"))
                    .optional(),
            ],
            Effect::seq(vec![
                Effect::ReturnToHand(Objects::Target(0)),
                Effect::PutCounters {
                    on: Objects::Target(1),
                    counter: CounterKind::PlusOnePlusOne,
                    count: Amount::Fixed(1),
                },
            ]),
        )
}

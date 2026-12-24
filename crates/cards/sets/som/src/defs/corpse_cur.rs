use crate::ids::CORPSE_CUR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Corpse Cur: Infect (This creature deals damage to creatures in the form of -1/-1 counters and to players in the form of poison counters.)
// When this creature enters, you may return target creature card with infect from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CORPSE_CUR,
        "Corpse Cur",
        "{4}",
        &["Phyrexian", "Dog"],
        2,
        2,
    )
    .also_type(CardType::Artifact)
    .with_keywords(&[Keyword::Infect])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .you_own()
                    .with_type(CardType::Creature)
                    .with_keyword(Keyword::Infect),
            )],
            Effect::Optional {
                effect: Box::new(Effect::ReturnToHand(Objects::Target(0))),
            },
        )
        .with_text("When this creature enters, you may return target creature card with infect from your graveyard to your hand."),
    )
}

use crate::helpers::*;
use crate::ids::SUMMON_BAHAMUT;
use mtg_engine_core::ability::{Ability, Keyword::Flying};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Aggregate, Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Summon: Bahamut: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after IV.)
// I, II — Destroy up to one target nonland permanent.
// III — Draw two cards.
// IV — Mega Flare — This creature deals damage equal to the total mana value of other permanents you control to each opponent.
// Flying
pub fn card() -> CardDefinition {
    CardDefinition::saga(SUMMON_BAHAMUT, "Summon: Bahamut", "{9}")
        .also_type(CardType::Creature)
        .with_subtypes(&["Saga", "Dragon"])
        .with_pt(9, 9)
        .with_keywords(&[Flying])
        .with_ability(
            Ability::chapter(
                &[1, 2],
                vec![TargetSpec::object(nonland_permanent()).optional()],
                Effect::Destroy(Objects::Target(0)),
            )
            .with_text("I, II — Destroy up to one target nonland permanent."),
        )
        .with_ability(
            Ability::chapter(&[3], vec![], Effect::draw(2)).with_text("III — Draw two cards."),
        )
        .with_ability(
            Ability::chapter(
                &[4],
                vec![],
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Players(PlayerRef::EachOpponent),
                    amount: Amount::Aggregate {
                        over: Objects::Matching(
                            ObjectFilter::permanent().you_control().other(),
                        ),
                        what: Aggregate::TotalManaValue,
                    },
                },
            )
            .with_text("IV — Mega Flare — This creature deals damage equal to the total mana value of other permanents you control to each opponent."),
        )
}

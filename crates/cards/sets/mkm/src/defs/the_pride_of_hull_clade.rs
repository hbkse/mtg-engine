use crate::helpers::*;
use crate::ids::THE_PRIDE_OF_HULL_CLADE;
use mtg_engine_core::ability::{
    Ability, DamageRecipient, Keyword::Defender, StaticAbility, Trigger, Who,
};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// The Pride of Hull Clade: This spell costs {X} less to cast, where X is the total toughness of creatures you control.
// Defender
// {2}{U}{U}: Until end of turn, target creature you control gets +1/+0, gains "Whenever this creature deals combat damage to a player, draw cards equal to its toughness," and can attack as though it didn't have defender.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THE_PRIDE_OF_HULL_CLADE,
        "The Pride of Hull Clade",
        "{10}{G}",
        &["Crocodile", "Elk", "Turtle"],
        2,
        15,
    )
    .legendary()
    .with_ability(Ability::CostsLessBy(Amount::Aggregate {
        over: Objects::Matching(creatures_you_control()),
        what: Aggregate::TotalToughness,
    }))
    .with_keywords(&[Defender])
    .with_ability(
        Ability::activated(
            vec![mana("{2}{U}{U}")],
            vec![TargetSpec::creature().you_control()],
            Effect::seq(vec![
                Effect::pump(0, 1, 0),
                Effect::gain_ability(
                    Objects::Target(0),
                    Ability::triggered(
                        Trigger::deals_damage(
                            ObjectFilter::attached_self(),
                            Some(true),
                            DamageRecipient::Player(Who::Any),
                        ),
                        vec![],
                        Effect::DrawCards {
                            player: PlayerRef::Controller,
                            count: Amount::Quantity {
                                of: Objects::This,
                                what: Quantity::Toughness,
                            },
                        },
                    )
                    .with_text("Whenever this creature deals combat damage to a player, draw cards equal to its toughness"),
                ),
                Effect::gain_ability(
                    Objects::Target(0),
                    Ability::Static(StaticAbility::AttackAsThoughNoDefender {
                        filter: ObjectFilter::attached_self(),
                    }),
                ),
            ]),
        )
        .with_text("{2}{U}{U}: Until end of turn, target creature you control gets +1/+0, gains \"Whenever this creature deals combat damage to a player, draw cards equal to its toughness,\" and can attack as though it didn't have defender."),
    )
}

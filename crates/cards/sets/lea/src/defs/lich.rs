use crate::ids::LICH;
use mtg_engine_core::ability::{Ability, Instead, ProposedEvent, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Lich: As this enchantment enters, you lose life equal to your life total.
// You don't lose the game for having 0 or less life.
// If you would gain life, draw that many cards instead.
// Whenever you're dealt damage, sacrifice that many nontoken permanents. If you can't, you lose the game.
// When this enchantment is put into a graveyard from the battlefield, you lose the game.
pub fn card() -> CardDefinition {
    let nontoken_permanents = ObjectFilter::permanent().you_control().token(false);
    let sacrifice = Effect::PlayerSacrifices {
        player: PlayerRef::Controller,
        filter: nontoken_permanents.clone(),
        count: Amount::EventAmount,
    };
    // "If you can't": that many is more than you have.
    let cant = Condition::AmountAtLeast {
        amount: Amount::Minus(
            Box::new(Amount::EventAmount),
            Box::new(Amount::Aggregate {
                over: Objects::Matching(nontoken_permanents),
                what: Aggregate::Count,
            }),
        ),
        n: 1,
    };
    let lose = Effect::LoseGame {
        player: PlayerRef::Controller,
    };
    CardDefinition::enchantment(LICH, "Lich", "{B}{B}{B}{B}")
        .with_ability(Ability::Static(StaticAbility::AsEntersEffect {
            effect: Box::new(Effect::LoseLife {
                player: PlayerRef::Controller,
                amount: Amount::LifeOf(PlayerRef::Controller),
            }),
        }))
        .with_ability(Ability::Static(StaticAbility::NoLossForZeroLife))
        .with_ability(Ability::Static(StaticAbility::Replace {
            event: ProposedEvent::life_gained(Who::You),
            instead: Instead::Effect(Box::new(Effect::DrawCards {
                player: PlayerRef::Controller,
                count: Amount::EventAmount,
            })),
        }))
        .with_ability(
            Ability::triggered(
                Trigger::player_dealt_damage(Who::You, None),
                vec![],
                Effect::if_else(
                    cant,
                    Effect::seq(vec![sacrifice.clone(), lose.clone()]),
                    sacrifice,
                ),
            )
            .with_text("Whenever you're dealt damage, sacrifice that many nontoken permanents. If you can't, you lose the game."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::put_into_graveyard_from(
                    ObjectFilter::attached_self(),
                    FilterZone::Battlefield,
                ),
                vec![],
                lose,
            )
            .with_text("When this enchantment is put into a graveyard from the battlefield, you lose the game."),
        )
}

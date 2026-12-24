use crate::ids::THE_FIRST_ERUPTION;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, ManaProduce, Objects, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind, Window};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::ObjectFilter;

// The First Eruption: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
// I — This Saga deals 1 damage to each creature without flying.
// II — Add {R}{R}.
// III — Sacrifice a Mountain. If you do, this Saga deals 3 damage to each creature.
pub fn card() -> CardDefinition {
    CardDefinition::saga(THE_FIRST_ERUPTION, "The First Eruption", "{2}{R}")
        .with_ability(
            Ability::chapter(
                &[1],
                vec![],
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Each(
                        ObjectFilter::creature()
                            .except(ObjectFilter::creature().with_keyword(Keyword::Flying)),
                    ),
                    amount: Amount::Fixed(1),
                },
            )
            .with_text("I — This Saga deals 1 damage to each creature without flying."),
        )
        .with_ability(
            Ability::chapter(
                &[2],
                vec![],
                Effect::produce(ManaProduce::Fixed(vec![ManaType::Red, ManaType::Red])),
            )
            .with_text("II — Add {R}{R}."),
        )
        .with_ability(
            Ability::chapter(
                &[3],
                vec![],
                Effect::seq(vec![
                    Effect::PlayerSacrifices {
                        player: PlayerRef::Controller,
                        filter: ObjectFilter::permanent().subtype("Mountain").you_control(),
                        count: Amount::Fixed(1),
                    },
                    Effect::when(
                        mtg_engine_core::effect::Condition::Happened {
                            event: EventFilter::new(EventKind::Sacrificed),
                            window: Window::ThisResolution,
                        },
                        Effect::DealDamage {
                            from: Objects::This,
                            to: DamageTo::Each(ObjectFilter::creature()),
                            amount: Amount::Fixed(3),
                        },
                    ),
                ]),
            )
            .with_text(
                "III — Sacrifice a Mountain. If you do, this Saga deals 3 damage to each creature.",
            ),
        )
}

use crate::helpers::*;
use crate::ids::FIRES_OF_MOUNT_DOOM;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::*;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayUntil, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::{FilterZone, ObjectFilter, Predicate, TargetSpec};

// Fires of Mount Doom: When Fires of Mount Doom enters, it deals 2 damage to target creature an opponent controls. Destroy all Equipment attached to that creature.
// {2}{R}: Exile the top card of your library. You may play that card this turn. When you play a card this way, Fires of Mount Doom deals 2 damage to each player.
pub fn card() -> CardDefinition {
    // Rules 400.7h-i: the spell it's cast as, the land it becomes.
    let that_spell = ObjectFilter::spell().with(Predicate::Is(Objects::named("exiled")));
    let that_land = ObjectFilter::in_zone(FilterZone::Any).became(Objects::named("exiled"));
    CardDefinition::enchantment(FIRES_OF_MOUNT_DOOM, "Fires of Mount Doom", "{2}{R}")
        .legendary()
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::creature().opponent_controls()],
                Effect::seq(vec![
                    Effect::damage(2, 0),
                    Effect::Destroy(Objects::Matching(
                        ObjectFilter::permanent()
                            .subtype("Equipment")
                            .attached_to(ObjectFilter::permanent().with(Predicate::IsTarget(0))),
                    )),
                ]),
            )
            .with_text("When Fires of Mount Doom enters, it deals 2 damage to target creature an opponent controls. Destroy all Equipment attached to that creature."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{2}{R}")],
                vec![],
                Effect::seq(vec![
                    may_play_top(1, None, PlayUntil::EndOfTurn),
                    Effect::delayed(
                        DelayedAt::WheneverThisTurn(Box::new(Trigger::AnyOf(vec![
                            Trigger::On(
                                EventFilter::new(EventKind::LandPlayed)
                                    .by(Who::You)
                                    .object(that_land),
                            ),
                            Trigger::casts(Who::You, that_spell),
                        ]))),
                        Effect::DealDamage {
                            from: Objects::This,
                            to: DamageTo::Players(PlayerRef::EachPlayer),
                            amount: Amount::Fixed(2),
                        },
                    ),
                ]),
            )
            .with_text("{2}{R}: Exile the top card of your library. You may play that card this turn. When you play a card this way, Fires of Mount Doom deals 2 damage to each player."),
        )
}

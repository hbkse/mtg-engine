use crate::ids::DELAYED_BLAST_FIREBALL;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Delayed Blast Fireball: Delayed Blast Fireball deals 2 damage to each opponent and each creature they control. If this spell was cast from exile, it deals 5 damage to each opponent and each creature they control instead.
// Foretell {4}{R}{R} (During your turn, you may pay {2} and exile this card from your hand face down. Cast it on a later turn for its foretell cost.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(
        DELAYED_BLAST_FIREBALL,
        "Delayed Blast Fireball",
        "{1}{R}{R}",
    )
    .spell(
        vec![],
        Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::Several(vec![
                DamageTo::Players(PlayerRef::EachOpponent),
                DamageTo::Each(ObjectFilter::creature().opponent_controls()),
            ]),
            // From exile for any reason (ruling); a copy wasn't cast.
            amount: Amount::IfElse {
                condition: Box::new(Condition::All(vec![
                    Condition::WasCast,
                    Condition::Matches {
                        what: Objects::This,
                        filter: ObjectFilter::spell().cast_from(FilterZone::Exile),
                    },
                ])),
                then: Box::new(Amount::Fixed(5)),
                otherwise: Box::new(Amount::Fixed(2)),
            },
        },
    )
    .with_ability(Ability::foretell("{4}{R}{R}"))
}

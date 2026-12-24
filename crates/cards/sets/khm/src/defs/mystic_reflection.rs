use crate::ids::MYSTIC_REFLECTION;
use mtg_engine_core::ability::{Ability, Instead, ProposedEvent, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{FilterZone, ObjectFilter, Predicate, TargetSpec};

// Mystic Reflection: Choose target nonlegendary creature. The next time one or more creatures or planeswalkers enter this turn, they enter as copies of the chosen creature.
// Foretell {U} (During your turn, you may pay {2} and exile this card from your hand face down. Cast it on a later turn for its foretell cost.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(MYSTIC_REFLECTION, "Mystic Reflection", "{1}{U}")
        .spell(
            vec![TargetSpec::object(ObjectFilter::creature().with(
                Predicate::Not(Box::new(Predicate::Supertype(vec![Supertype::Legendary]))),
            ))],
            // Rules 614.1c / 707.5 / 611.2a: used up by the next event in
            // which creatures or planeswalkers enter this turn; "the chosen
            // creature" is bound as this resolves.
            Effect::grant_player_abilities(vec![Ability::Static(StaticAbility::Replace {
                event: ProposedEvent::Enters {
                    what: ObjectFilter::permanent()
                        .any_type(&[CardType::Creature, CardType::Planeswalker]),
                },
                instead: Instead::NextTimeOnly(Box::new(Instead::EnterAsCopyOf(
                    ObjectFilter::in_zone(FilterZone::Any).with(Predicate::IsTarget(0)),
                ))),
            })]),
        )
        .with_ability(Ability::foretell("{U}"))
}

use crate::helpers::*;
use crate::ids::AURIOK_SIEGE_SLED;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Restriction;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::Predicate;
use mtg_engine_core::target::TargetSpec;

// Auriok Siege Sled: {1}: Target artifact creature blocks this creature this turn if able.
// {1}: Target artifact creature can't block this creature this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AURIOK_SIEGE_SLED,
        "Auriok Siege Sled",
        "{6}",
        &["Juggernaut"],
        3,
        5,
    )
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::activated(
            vec![mana("{1}")],
            vec![TargetSpec::object(
                ObjectFilter::creature().with(Predicate::Type(vec![CardType::Artifact])),
            )],
            Effect::must_block(Objects::Target(0), Objects::This),
        )
        .with_text("{1}: Target artifact creature blocks this creature this turn if able."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{1}")],
            vec![TargetSpec::object(
                ObjectFilter::creature().with(Predicate::Type(vec![CardType::Artifact])),
            )],
            Effect::restrict(
                Objects::Target(0),
                Restriction::CantBlockCreatures(ObjectFilter::attached_self()),
            ),
        )
        .with_text("{1}: Target artifact creature can't block this creature this turn."),
    )
}

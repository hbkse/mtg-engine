use crate::ids::PURGE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::Predicate;
use mtg_engine_core::target::TargetSpec;

// Purge: Destroy target artifact creature or black creature. It can't be regenerated.
pub fn card() -> CardDefinition {
    CardDefinition::instant(PURGE, "Purge", "{1}{W}").spell(
        vec![TargetSpec::object(ObjectFilter::creature().any_of(vec![
            ObjectFilter::creature().with(Predicate::Type(vec![CardType::Artifact])),
            ObjectFilter::creature().color(Color::Black),
        ]))],
        Effect::destroy_no_regeneration(Objects::Target(0)),
    )
}

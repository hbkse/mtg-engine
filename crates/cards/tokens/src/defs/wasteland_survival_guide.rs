use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

/// Wasteland Survival Guide: a colorless Equipment artifact token with
/// "Equipped creature gets +1/+1 for each quest counter among permanents you
/// control" and equip {1}. (A "Book Equipment" by the text of the card that
/// makes it, Moira Brown, Guide Author.)
pub fn token() -> CardDefinition {
    let quests = || Amount::Aggregate {
        over: Objects::Matching(ObjectFilter::permanent().you_control()),
        what: Aggregate::TotalCounters(CounterKind::Named("quest".to_string())),
    };
    CardDefinition::artifact_token("Wasteland Survival Guide", &["Book", "Equipment"])
        .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached(),
            power: quests(),
            toughness: quests(),
        }))
        .with_ability(Ability::equip("{1}"))
}

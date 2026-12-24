use crate::ids::BREAK_THE_ICE;
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Break the Ice: Destroy target land that is snow or could produce {C}.
// Overload {4}{B}{B} (You may cast this spell for its overload cost. If you do, change "target" in its text to "each.")
pub fn card() -> CardDefinition {
    // Rule 106.7: what its mana abilities would produce, usable now or not.
    let lands = || {
        ObjectFilter::permanent()
            .with_type(CardType::Land)
            .any_of(vec![
                ObjectFilter::permanent().supertype(Supertype::Snow),
                ObjectFilter::permanent().could_produce(ManaType::Colorless),
            ])
    };
    CardDefinition::sorcery(BREAK_THE_ICE, "Break the Ice", "{B}{B}")
        .spell(
            vec![TargetSpec::object(lands())],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_overload("{4}{B}{B}", Effect::Destroy(Objects::Matching(lands())))
}

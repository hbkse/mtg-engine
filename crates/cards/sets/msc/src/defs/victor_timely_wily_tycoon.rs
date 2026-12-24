use crate::ids::VICTOR_TIMELY_WILY_TYCOON;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Victor Timely, Wily Tycoon: When Victor Timely enters, you may cast target artifact, instant, or sorcery card with mana value 4 or less from your graveyard without paying its mana cost. If that spell would be put into your graveyard, exile it instead.
pub fn card() -> CardDefinition {
    CardDefinition::creature(VICTOR_TIMELY_WILY_TYCOON, "Victor Timely, Wily Tycoon", "{4}{U}", &["Human", "Artificer", "Villain"], 3, 4)
.legendary()
.with_ability(Ability::triggered(
    Trigger::this_enters(),
    vec![TargetSpec::object(
        ObjectFilter::card_in_graveyard().you_own().any_type(&[CardType::Artifact, CardType::Instant, CardType::Sorcery]).max_mana_value(4),
    )],
    Effect::may_cast(Objects::Target(0), true).exiled_instead_of_graveyard(),
).with_text("When Victor Timely enters, you may cast target artifact, instant, or sorcery card with mana value 4 or less from your graveyard without paying its mana cost. If that spell would be put into your graveyard, exile it instead."))
}

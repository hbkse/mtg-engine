use crate::ids::TELIMTOR;
use mtg_engine_core::ability::{Ability, KeywordAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Telim'Tor: Flanking (Whenever a creature without flanking blocks this creature, the blocking creature gets -1/-1 until end of turn.)
// Whenever Telim'Tor attacks, all attacking creatures with flanking get +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(TELIMTOR, "Telim'Tor", "{4}{R}", &["Human", "Knight"], 2, 2)
        .legendary()
        .with_ability(Ability::flanking())
        .with_ability(
            Ability::triggered(
                Trigger::this_attacks(),
                vec![],
                Effect::pump(
                    Objects::Matching(
                        ObjectFilter::creature()
                            .attacking()
                            .with_keyword_ability(KeywordAbility::Flanking, true),
                    ),
                    1,
                    1,
                ),
            )
            .with_text("Whenever Telim'Tor attacks, all attacking creatures with flanking get +1/+1 until end of turn."),
        )
}

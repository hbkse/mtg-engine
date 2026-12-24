use crate::ids::MUTINOUS_MASSACRE;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, Predicate};

// Mutinous Massacre: Choose odd or even. Destroy each creature with mana value of the chosen quality. Then gain control of all creatures until end of turn. Untap them. They gain haste until end of turn. (Zero is even.)
pub fn card() -> CardDefinition {
    let all = || Objects::Matching(ObjectFilter::creature());
    CardDefinition::sorcery(MUTINOUS_MASSACRE, "Mutinous Massacre", "{3}{B}{B}{R}{R}").spell(
        vec![],
        Effect::seq(vec![
            // "Choose odd or even" as it resolves (rule 608.2d); 202.3: a
            // mana value's parity.
            Effect::ChoiceOf(vec![
                Effect::Destroy(Objects::Matching(
                    ObjectFilter::creature().with(Predicate::ManaValueParity(1)),
                )),
                Effect::Destroy(Objects::Matching(
                    ObjectFilter::creature().even_mana_value(),
                )),
            ]),
            Effect::GainControl {
                what: all(),
                player: PlayerRef::Controller,
                until_end_of_turn: true,
            },
            Effect::Untap(all()),
            Effect::gain_keyword(all(), Keyword::Haste),
        ]),
    )
}

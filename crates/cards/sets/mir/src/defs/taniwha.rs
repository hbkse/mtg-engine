use crate::ids::TANIWHA;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Taniwha: Trample
// Phasing (This phases in or out before you untap during each of your untap steps. While it's phased out, it's treated as though it doesn't exist.)
// At the beginning of your upkeep, all lands you control phase out. (They phase in before you untap during your next untap step.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(TANIWHA, "Taniwha", "{3}{U}{U}", &["Serpent"], 7, 7)
        .legendary()
        .with_keywords(&[Keyword::Trample, Keyword::Phasing])
        .with_ability(
            Ability::triggered(
                Trigger::your_upkeep(),
                vec![],
                Effect::phase_out(Objects::Matching(
                    ObjectFilter::permanent()
                        .with_type(CardType::Land)
                        .you_control(),
                )),
            )
            .with_text("At the beginning of your upkeep, all lands you control phase out."),
        )
}

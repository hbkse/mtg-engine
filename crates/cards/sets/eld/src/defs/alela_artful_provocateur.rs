use crate::helpers::*;
use crate::ids::ALELA_ARTFUL_PROVOCATEUR;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Alela, Artful Provocateur: Flying, deathtouch, lifelink
// Other creatures you control with flying get +1/+0.
// Whenever you cast an artifact or enchantment spell, create a 1/1 blue Faerie creature token with flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ALELA_ARTFUL_PROVOCATEUR,
        "Alela, Artful Provocateur",
        "{1}{W}{U}{B}",
        &["Faerie", "Warlock"],
        2,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying, Keyword::Deathtouch, Keyword::Lifelink])
    .with_ability(Ability::anthem(
        creatures_you_control()
            .with_keyword(Keyword::Flying)
            .other(),
        1,
        0,
    ))
    .with_ability(
        Ability::triggered(
            Trigger::casts(
                Who::You,
                ObjectFilter::spell()
                    .with_type(CardType::Artifact)
                    .with_type(CardType::Enchantment),
            ),
            vec![],
            Effect::create_tokens(token("eld", token_ids::FAERIE_1_1_BLUE_FLYING), 1),
        )
        .with_text("Whenever you cast an artifact or enchantment spell, create a 1/1 blue Faerie creature token with flying."),
    )
}

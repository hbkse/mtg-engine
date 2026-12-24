use crate::ids::HOMARID_WARRIOR;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::mana::ManaCost;

// Homarid Warrior: {U}: This creature gains shroud until end of turn and doesn't untap during your next untap step. Tap it. (A creature with shroud can't be the target of spells or abilities.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HOMARID_WARRIOR,
        "Homarid Warrior",
        "{4}{U}",
        &["Homarid", "Warrior"],
        3,
        3,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Mana(ManaCost::parse("{U}").unwrap())],
            vec![],
            Effect::seq(vec![
                Effect::gain_keyword(Objects::This, Keyword::Shroud),
                Effect::doesnt_untap_during_next_untap_step(
                    Objects::This,
                    Some(PlayerRef::Controller),
                ),
                Effect::Tap(Objects::This),
            ]),
        )
        .with_text("{U}: This creature gains shroud until end of turn and doesn't untap during your next untap step. Tap it."),
    )
}

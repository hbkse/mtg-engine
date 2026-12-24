use crate::helpers::*;
use crate::ids::VEIL_OF_SECRECY;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::ability::Restriction;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::TargetSpec;

// Veil of Secrecy: Target creature gains shroud until end of turn and can't be blocked this turn. (A creature with shroud can't be the target of spells or abilities.)
// Splice onto Arcane—Return a blue creature you control to its owner's hand. (As you cast an Arcane spell, you may reveal this card from your hand and pay its splice cost. If you do, add this card's effects to that spell.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(VEIL_OF_SECRECY, "Veil of Secrecy", "{1}{U}")
        .with_subtypes(&["Arcane"])
        .with_ability(Ability::splice_onto_arcane_with(vec![
            Cost::return_permanent(creatures_you_control().color(Color::Blue)),
        ]))
        .spell(
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                Effect::gain_keyword(Objects::Target(0), Keyword::Shroud),
                Effect::restrict(Objects::Target(0), Restriction::CantBeBlocked),
            ]),
        )
}

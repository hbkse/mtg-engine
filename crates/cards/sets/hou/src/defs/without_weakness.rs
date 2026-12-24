use crate::helpers::*;
use crate::ids::WITHOUT_WEAKNESS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Without Weakness: Target creature you control gains indestructible until end of turn. (Damage and effects that say "destroy" don't destroy it. If its toughness is 0 or less, it still dies.)
// Cycling {2} ({2}, Discard this card: Draw a card.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(WITHOUT_WEAKNESS, "Without Weakness", "{1}{B}")
        .spell(
            vec![TargetSpec::object(creatures_you_control())],
            Effect::gain_keyword(Objects::Target(0), Keyword::Indestructible),
        )
        .with_ability(Ability::cycling("{2}"))
}

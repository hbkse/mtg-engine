use crate::helpers::*;
use crate::ids::AKROMAS_BLESSING;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Akroma's Blessing: Choose a color. Creatures you control gain protection from the chosen color until end of turn.
// Cycling {W} ({W}, Discard this card: Draw a card.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(AKROMAS_BLESSING, "Akroma's Blessing", "{2}{W}")
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::ChooseColor,
                Effect::gain_ability(
                    Objects::Matching(creatures_you_control()),
                    Ability::ProtectionFrom(ObjectFilter::in_zone(FilterZone::Any).chosen_color()),
                ),
            ]),
        )
        .with_ability(Ability::cycling("{W}"))
}

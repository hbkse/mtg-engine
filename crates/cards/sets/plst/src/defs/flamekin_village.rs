use crate::helpers::*;
use crate::ids::FLAMEKIN_VILLAGE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::*;
use mtg_engine_core::target::*;

// Flamekin Village: As this land enters, you may reveal an Elemental card from your hand. If you don't, this land enters tapped.
// {T}: Add {R}.
// {R}, {T}: Target creature gains haste until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::land(FLAMEKIN_VILLAGE, "Flamekin Village")
        .with_ability(Ability::Static(
            StaticAbility::reveal_from_hand_or_enters_tapped(
                ObjectFilter::card_in_hand().subtype("Elemental"),
            ),
        ))
        .with_ability(Ability::tap_for_mana(ManaType::Red))
        .with_ability(
            Ability::activated(
                vec![mana("{R}"), Cost::Tap],
                vec![TargetSpec::creature()],
                Effect::gain_keyword(Objects::Target(0), Keyword::Haste),
            )
            .with_text("{R}, {T}: Target creature gains haste until end of turn."),
        )
}

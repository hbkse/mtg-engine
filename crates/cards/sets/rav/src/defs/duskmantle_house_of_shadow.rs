use crate::helpers::*;
use crate::ids::DUSKMANTLE_HOUSE_OF_SHADOW;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::*;
use mtg_engine_core::target::*;

// Duskmantle, House of Shadow: {T}: Add {C}.
// {U}{B}, {T}: Target player mills a card.
pub fn card() -> CardDefinition {
    CardDefinition::land(DUSKMANTLE_HOUSE_OF_SHADOW, "Duskmantle, House of Shadow")
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(
            Ability::activated(
                vec![mana("{U}{B}"), Cost::Tap],
                vec![TargetSpec::player()],
                Effect::Mill {
                    player: PlayerRef::Target(0),
                    count: Amount::Fixed(1),
                },
            )
            .with_text("{U}{B}, {T}: Target player mills a card."),
        )
}

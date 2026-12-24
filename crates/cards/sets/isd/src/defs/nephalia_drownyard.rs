use crate::helpers::*;
use crate::ids::NEPHALIA_DROWNYARD;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::*;
use mtg_engine_core::target::*;

// Nephalia Drownyard: {T}: Add {C}.
// {1}{U}{B}, {T}: Target player mills three cards.
pub fn card() -> CardDefinition {
    CardDefinition::land(NEPHALIA_DROWNYARD, "Nephalia Drownyard")
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(
            Ability::activated(
                vec![mana("{1}{U}{B}"), Cost::Tap],
                vec![TargetSpec::player()],
                Effect::Mill {
                    player: PlayerRef::Target(0),
                    count: Amount::Fixed(3),
                },
            )
            .with_text("{1}{U}{B}, {T}: Target player mills three cards."),
        )
}

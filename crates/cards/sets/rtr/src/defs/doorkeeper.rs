use crate::helpers::*;
use crate::ids::DOORKEEPER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Doorkeeper: Defender
// {2}{U}, {T}: Target player mills X cards, where X is the number of creatures you control with defender.
pub fn card() -> CardDefinition {
    CardDefinition::creature(DOORKEEPER, "Doorkeeper", "{1}{U}", &["Homunculus"], 0, 4)
        .with_keywords(&[Keyword::Defender])
        .with_ability(
            Ability::activated(
                vec![mana("{2}{U}"), Cost::Tap],
                vec![TargetSpec::player()],
                Effect::Mill {
                    player: PlayerRef::Target(0),
                    count: count(
                        ObjectFilter::creature()
                            .you_control()
                            .with_keyword(Keyword::Defender),
                    ),
                },
            )
            .with_text("{2}{U}, {T}: Target player mills X cards, where X is the number of creatures you control with defender."),
        )
}

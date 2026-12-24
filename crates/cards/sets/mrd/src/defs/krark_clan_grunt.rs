use crate::ids::KRARK_CLAN_GRUNT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType::Artifact;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;

// Krark-Clan Grunt: Sacrifice an artifact: This creature gets +1/+0 and gains first strike until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(KRARK_CLAN_GRUNT, "Krark-Clan Grunt", "{2}{R}", &["Goblin", "Warrior"], 2, 2)
.with_ability(Ability::activated(vec![Cost::SacrificeMatching(
                ObjectFilter::permanent().with_type(Artifact),
            )], vec![], Effect::seq(vec![
                    Effect::Pump {
                        what: Objects::This,
                        power: Amount::Fixed(1),
                        toughness: Amount::Fixed(0),
                    },
                    Effect::gain_keyword(Objects::This, Keyword::FirstStrike),
                ])).with_text("Sacrifice an artifact: This creature gets +1/+0 and gains first strike until end of turn."))
}

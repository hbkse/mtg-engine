use crate::ids::HOTFOOT_GNOME;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Hotfoot Gnome: Haste
// {T}: Another target creature gains haste until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(HOTFOOT_GNOME, "Hotfoot Gnome", "{2}{R}", &["Gnome"], 3, 1)
        .also_type(CardType::Artifact)
        .with_keywords(&[Keyword::Haste])
        .with_ability(
            Ability::activated(
                vec![Cost::Tap],
                vec![TargetSpec::object(ObjectFilter::creature().other())],
                Effect::gain_keyword(Objects::Target(0), Keyword::Haste),
            )
            .with_text("{T}: Another target creature gains haste until end of turn."),
        )
}
